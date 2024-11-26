#ifndef NANODESU_NAV2_CONTROLLER__PRELUDE_HPP
#define NANODESU_NAV2_CONTROLLER__PRELUDE_HPP

#include <tf2_ros/buffer.h>

#include <memory>
#include <nav2_costmap_2d/costmap_2d_ros.hpp>
#include <nav_msgs/msg/detail/path__struct.hpp>
#include <rclcpp/clock.hpp>
#include <rclcpp/duration.hpp>
#include <rclcpp/logger.hpp>

#include "nav2_core/controller.hpp"

namespace nanodesu_nav2_controller {
class PidController {
 private:
  float kp;        //比例系数
  float ki;        //积分系数
  float kd;        //微分系数
  float e;         //误差
  float e_pre;     //上一次误差
  float integral;  //积分项
 public:
  PidController(float kp_, float ki_, float kd_) : kp(kp_), ki(ki_), kd(kd_) {}
  float control(float target, float actual) {
    float u;
    e = target - actual;
    integral += e;
    u = kp * e + ki * integral + kd * (e - e_pre);
    e_pre = e;
    return u;
  }
};

class NanodesuController : public nav2_core::Controller {
 public:
  NanodesuController() = default;
  ~NanodesuController() override = default;

  void configure(const rclcpp_lifecycle::LifecycleNode::WeakPtr& parent,
                 std::string name, const std::shared_ptr<tf2_ros::Buffer> tf,
                 const std::shared_ptr<nav2_costmap_2d::Costmap2DROS>
                     costmap_ros) override;

  void cleanup() override;
  void activate() override;
  void deactivate() override;
  void setSpeedLimit(const double& speed_limit,
                     const bool& percentage) override;

  geometry_msgs::msg::TwistStamped computeVelocityCommands(
      const geometry_msgs::msg::PoseStamped& pose,
      const geometry_msgs::msg::Twist& velocity,
      nav2_core::GoalChecker* goal_checker) override;

  void setPlan(const nav_msgs::msg::Path& path) override;

 protected:
  nav_msgs::msg::Path transformGlobalPlan(
      const geometry_msgs::msg::PoseStamped& pose);

  bool transformPose(const std::shared_ptr<tf2_ros::Buffer> tf,
                     const std::string frame,
                     const geometry_msgs::msg::PoseStamped& in_pose,
                     geometry_msgs::msg::PoseStamped& out_pose,
                     const rclcpp::Duration& transform_tolerance) const;
  rclcpp_lifecycle::LifecycleNode::WeakPtr node;
  std::shared_ptr<tf2_ros::Buffer> tf;
  std::string plugin_name;
  rclcpp::Logger logger{rclcpp::get_logger("NanodesuController")};
  rclcpp::Clock::SharedPtr clock;
  std::shared_ptr<nav2_costmap_2d::Costmap2DROS> costmap;
  nav_msgs::msg::Path global_plan;
  rclcpp::Duration transform_tolerance{0, 0};
  PidController x_controller{1.0, 0.0, 0.0};
  PidController y_controller{1.0, 0.0, 0.0};
  PidController a_controller{0.5, 0.0, 0.0};
};
}  // namespace nanodesu_nav2_controller

#endif