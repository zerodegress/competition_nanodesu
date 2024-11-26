import rclpy
from rclpy.node import Node
from geometry_msgs.msg import Pose
from tf2_ros import TransformListener, Buffer


class RobotPosePublisher(Node):
    def __init__(self):
        super().__init__('robot_pose_publisher')
        self.publisher = self.create_publisher(Pose, '/robot_pose', qos_profile=10)
        timer_period = 0.05  # 20 Hz
        self.timer = self.create_timer(timer_period, self.timer_callback)
        self.pose = Pose()
        self.initialize_pose()
        self.tf_buffer = Buffer()
        self.tf_listener = TransformListener(self.tf_buffer, self)

    def initialize_pose(self):
        # 设置初始位姿 (可以根据需求调整)
        self.pose.position.x = 0.0
        self.pose.position.y = 0.0
        self.pose.position.z = 0.0
        self.pose.orientation.x = 0.0
        self.pose.orientation.y = 0.0
        self.pose.orientation.z = 0.0
        self.pose.orientation.w = 1.0

    def timer_callback(self):
        try:
            transform = self.tf_buffer.lookup_transform('map', 'base_link', rclpy.time.Time())
            self.pose.position.x = transform.transform.translation.x
            self.pose.position.y = transform.transform.translation.y
            self.pose.position.z = transform.transform.translation.z
            self.pose.orientation.x = transform.transform.rotation.x
            self.pose.orientation.y = transform.transform.rotation.y
            self.pose.orientation.z = transform.transform.rotation.z
            self.pose.orientation.w = transform.transform.rotation.w

            # 打印位姿数据到控制台（可选）
            # self.get_logger().info(f'Publishing pose: {self.pose}')

            # 发布位姿消息
            self.publisher.publish(self.pose)
        except:  # noqa: E722
            return


def main(args=None):
    rclpy.init(args=args)
    node = RobotPosePublisher()

    try:
        rclpy.spin(node)  # 保持节点运行
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()
