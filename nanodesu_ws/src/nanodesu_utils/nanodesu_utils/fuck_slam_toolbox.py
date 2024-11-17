#!/usr/bin/python3
import rclpy
import rclpy.clock
from rclpy.node import Node
from rclpy.qos import QoSProfile

from sensor_msgs.msg import LaserScan

from math import ceil


class FuckSlamToolbox(Node):
    def __init__(self):
        super().__init__('fuck_slam_toolbox', namespace='nanodesu_utils')
        self.range_len = -1
        filtered = self.create_publisher(
            LaserScan,
            '/laser_scan_filtered',
            qos_profile=10,
        )

        def filter(data: LaserScan):
            now = rclpy.clock.Clock().now()
            data.header.stamp = now.to_msg()
            data.time_increment = 0.0000004
            data.scan_time = 0.0000004 * 360.0
            filtered.publish(data)

        self.create_subscription(
            LaserScan,
            '/laser_scan_as_filtered',
            filter,
            qos_profile=QoSProfile(depth=10, reliability=rclpy.qos.ReliabilityPolicy.BEST_EFFORT),
        )


def main(args=None):
    rclpy.init(args=args)

    teleop = FuckSlamToolbox()

    rclpy.spin(teleop)

    # Destroy the node explicitly
    # (optional - otherwise it will be done automatically
    # when the garbage collector destroys the node object)
    teleop.destroy_node()
    rclpy.shutdown()


if __name__ == '__main__':
    main()
