#include <tf2/LinearMath/Quaternion.h>
#include <tf2/impl/utils.h>

#include <cmath>
#include <nav2_core/planner_exceptions.hpp>
#include <nav2_util/geometry_utils.hpp>
#include <nav2_util/node_utils.hpp>
#include <rclcpp/duration.hpp>
#include <rclcpp/logging.hpp>
#include <rclcpp/parameter_value.hpp>

#include "nanodesu_nav2_controller/prelude.hpp"

using nav2_util::declare_parameter_if_not_declared;
using nav2_util::geometry_utils::euclidean_distance;

namespace nanodesu_nav2_controller {
double quaternion_to_yaw(const tf2::Quaternion& quaternion) {
  // 将四元数转换为旋转矩阵
  tf2::Matrix3x3 rotationMatrix(quaternion);

  // 提取 roll, pitch 和 yaw
  double roll, pitch, yaw;
  rotationMatrix.getRPY(roll, pitch, yaw);

  // 返回 yaw（平面角度）
  return yaw;
}

/**
 * Find element in iterator with the minimum calculated value
 */
template <typename Iter, typename Getter>
Iter min_by(Iter begin, Iter end, Getter getCompareVal) {
  if (begin == end) {
    return end;
  }
  auto lowest = getCompareVal(*begin);
  Iter lowest_it = begin;
  for (Iter it = ++begin; it != end; ++it) {
    auto comp = getCompareVal(*it);
    if (comp < lowest) {
      lowest = comp;
      lowest_it = it;
    }
  }
  return lowest_it;
}

void NanodesuController::configure(
    const rclcpp_lifecycle::LifecycleNode::WeakPtr& parent, std::string name,
    const std::shared_ptr<tf2_ros::Buffer> tf_,
    const std::shared_ptr<nav2_costmap_2d::Costmap2DROS> costmap_ros) {
  this->node = parent;

  auto node_ = this->node.lock();

  this->costmap = costmap_ros;
  this->tf = tf_;
  this->plugin_name = name;
  this->logger = node_->get_logger();
  this->clock = node_->get_clock();

  declare_parameter_if_not_declared(node_,
                                    this->plugin_name + ".transform_tolerance",
                                    rclcpp::ParameterValue(0.1));
  declare_parameter_if_not_declared(node_, this->plugin_name + ".x_k",
                                    rclcpp::ParameterValue(1.0));
  declare_parameter_if_not_declared(node_, this->plugin_name + ".y_k",
                                    rclcpp::ParameterValue(1.0));
  declare_parameter_if_not_declared(node_, this->plugin_name + ".a_k",
                                    rclcpp::ParameterValue(0.5));

  double transform_tolerance_;
  node_->get_parameter(this->plugin_name + ".transform_tolerance",
                       transform_tolerance_);
  float x_k, y_k, a_k;
  node_->get_parameter(this->plugin_name + ".x_k", x_k);
  node_->get_parameter(this->plugin_name + ".y_k", y_k);
  node_->get_parameter(this->plugin_name + ".a_k", a_k);

  this->x_controller = {x_k, 0.0, 0.0};
  this->y_controller = {y_k, 0.0, 0.0};
  this->a_controller = {a_k, 0.0, 0.0};

  this->transform_tolerance =
      rclcpp::Duration::from_seconds(transform_tolerance_);
}

void NanodesuController::cleanup() {
  RCLCPP_INFO(this->logger,
              "Cleaning up controller: %s of type "
              "nanodesu_nav2_controller::NanodesuController",
              this->plugin_name.c_str());
}

void NanodesuController::activate() {
  RCLCPP_INFO(this->logger,
              "Activating controller: %s of type "
              "nanodesu_nav2_controller::NanodesuController\"  %s",
              this->plugin_name.c_str(), this->plugin_name.c_str());
}

void NanodesuController::deactivate() {
  RCLCPP_INFO(this->logger,
              "Dectivating controller: %s of type "
              "nanodesu_nav2_controller::NanodesuController\"  %s",
              this->plugin_name.c_str(), this->plugin_name.c_str());
}

void NanodesuController::setSpeedLimit(const double& speed_limit,
                                       const bool& percentage) {
  (void)speed_limit;
  (void)percentage;
}

geometry_msgs::msg::TwistStamped NanodesuController::computeVelocityCommands(
    const geometry_msgs::msg::PoseStamped& pose,
    const geometry_msgs::msg::Twist& velocity,
    nav2_core::GoalChecker* goal_checker) {
  (void)velocity;
  (void)goal_checker;

  auto transformed_plan = transformGlobalPlan(pose);

  // Find the first pose which is at a distance greater than the specified
  // lookahed distance
  auto goal_pose_it = std::find_if(
      transformed_plan.poses.begin(), transformed_plan.poses.end(),
      [&](const auto& ps) {
        return hypot(ps.pose.position.x, ps.pose.position.y) >= 0.4;
      });

  // If the last pose is still within lookahed distance, take the last pose
  if (goal_pose_it == transformed_plan.poses.end()) {
    goal_pose_it = std::prev(transformed_plan.poses.end());
  }
  auto goal_pose = goal_pose_it->pose;

  auto err_x = goal_pose.position.x;
  auto err_y = goal_pose.position.y;
  // auto err_a = std::atan2(err_y, err_x);

  // if (err_x < 0.1 && err_y < 0.1) {
  //   tf2::Quaternion tfquat;
  //   tf2::fromMsg(goal_pose.orientation, tfquat);
  //   err_a = quaternion_to_yaw(tfquat);
  // }

  geometry_msgs::msg::TwistStamped cmd_vel;
  cmd_vel.header.frame_id = pose.header.frame_id;
  cmd_vel.header.stamp = this->clock->now();
  cmd_vel.twist.linear.x = this->x_controller.control(err_x, 0);
  cmd_vel.twist.linear.y = this->y_controller.control(err_y, 0);
  // cmd_vel.twist.angular.z =
  //     err_a > 0.0 ? 2.0 : -2.0;  // this->a_controller.control(err_a, 0);

  return cmd_vel;
}

void NanodesuController::setPlan(const nav_msgs::msg::Path& path) {
  this->global_plan = path;
}

nav_msgs::msg::Path NanodesuController::transformGlobalPlan(
    const geometry_msgs::msg::PoseStamped& pose) {
  // Original mplementation taken fron nav2_dwb_controller
  auto transform_tolerance_ = this->transform_tolerance;

  auto global_plan_ = this->global_plan;
  if (global_plan_.poses.empty()) {
    throw nav2_core::PlannerException("Received plan with zero length");
  }

  // let's get the pose of the robot in the frame of the plan
  geometry_msgs::msg::PoseStamped robot_pose;
  if (!transformPose(this->tf, global_plan_.header.frame_id, pose, robot_pose,
                     transform_tolerance_)) {
    throw nav2_core::PlannerException(
        "Unable to transform robot pose into global plan's frame");
  }

  // We'll discard points on the plan that are outside the local costmap
  nav2_costmap_2d::Costmap2D* costmap_ = this->costmap->getCostmap();
  double dist_threshold =
      std::max(costmap_->getSizeInCellsX(), costmap_->getSizeInCellsY()) *
      costmap_->getResolution() / 2.0;

  // First find the closest pose on the path to the robot
  auto transformation_begin =
      min_by(global_plan_.poses.begin(), global_plan_.poses.end(),
             [&robot_pose](const geometry_msgs::msg::PoseStamped& ps) {
               return euclidean_distance(robot_pose, ps);
             });

  // From the closest point, look for the first point that's further then
  // dist_threshold from the robot. These points are definitely outside of the
  // costmap so we won't transform them.
  auto transformation_end =
      std::find_if(transformation_begin, end(global_plan_.poses),
                   [&](const auto& global_plan_pose) {
                     return euclidean_distance(robot_pose, global_plan_pose) >
                            dist_threshold;
                   });

  // Helper function for the transform below. Transforms a PoseStamped from
  // global frame to local
  auto transformGlobalPoseToLocal = [&](const auto& global_plan_pose) {
    // We took a copy of the pose, let's lookup the transform at the current
    // time
    geometry_msgs::msg::PoseStamped stamped_pose, transformed_pose;
    stamped_pose.header.frame_id = global_plan_.header.frame_id;
    stamped_pose.header.stamp = pose.header.stamp;
    stamped_pose.pose = global_plan_pose.pose;
    transformPose(this->tf, this->costmap->getBaseFrameID(), stamped_pose,
                  transformed_pose, transform_tolerance_);
    return transformed_pose;
  };

  // Transform the near part of the global plan into the robot's frame of
  // reference.
  nav_msgs::msg::Path transformed_plan;
  std::transform(transformation_begin, transformation_end,
                 std::back_inserter(transformed_plan.poses),
                 transformGlobalPoseToLocal);
  transformed_plan.header.frame_id = this->costmap->getBaseFrameID();
  transformed_plan.header.stamp = pose.header.stamp;

  // Remove the portion of the global plan that we've already passed so we don't
  // process it on the next iteration (this is called path pruning)
  global_plan_.poses.erase(begin(global_plan_.poses), transformation_begin);
  // global_pub_->publish(transformed_plan);

  if (transformed_plan.poses.empty()) {
    throw nav2_core::PlannerException("Resulting plan has 0 poses in it.");
  }

  return transformed_plan;
}

bool NanodesuController::transformPose(
    const std::shared_ptr<tf2_ros::Buffer> tf_, const std::string frame,
    const geometry_msgs::msg::PoseStamped& in_pose,
    geometry_msgs::msg::PoseStamped& out_pose,
    const rclcpp::Duration& transform_tolerance_) const {
  // Implementation taken as is fron nav_2d_utils in nav2_dwb_controller

  if (in_pose.header.frame_id == frame) {
    out_pose = in_pose;
    return true;
  }

  try {
    tf_->transform(in_pose, out_pose, frame);
    return true;
  } catch (tf2::ExtrapolationException& ex) {
    auto transform = tf_->lookupTransform(frame, in_pose.header.frame_id,
                                          tf2::TimePointZero);
    if ((rclcpp::Time(in_pose.header.stamp) -
         rclcpp::Time(transform.header.stamp)) > transform_tolerance_) {
      RCLCPP_ERROR(rclcpp::get_logger("tf_help"),
                   "Transform data too old when converting from %s to %s",
                   in_pose.header.frame_id.c_str(), frame.c_str());
      RCLCPP_ERROR(rclcpp::get_logger("tf_help"),
                   "Data time: %ds %uns, Transform time: %ds %uns",
                   in_pose.header.stamp.sec, in_pose.header.stamp.nanosec,
                   transform.header.stamp.sec, transform.header.stamp.nanosec);
      return false;
    } else {
      tf2::doTransform(in_pose, out_pose, transform);
      return true;
    }
  } catch (tf2::TransformException& ex) {
    RCLCPP_ERROR(rclcpp::get_logger("tf_help"),
                 "Exception in transformPose: %s", ex.what());
    return false;
  }
  return false;
}

}  // namespace nanodesu_nav2_controller

// Register this controller as a nav2_core plugin
#include "pluginlib/class_list_macros.hpp"
PLUGINLIB_EXPORT_CLASS(nanodesu_nav2_controller::NanodesuController,
                       nav2_core::Controller)