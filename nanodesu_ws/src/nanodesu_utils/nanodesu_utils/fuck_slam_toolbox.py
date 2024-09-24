#!/usr/bin/python3
import rclpy
from rclpy.node import Node

from sensor_msgs.msg import LaserScan

from math import floor


class FuckSlamToolbox(Node):
    def __init__(self):
        super().__init__('fuck_slam_toolbox', namespace='nanodesu_utils')
        self.range_len = -1
        filtered = self.create_publisher(LaserScan, '/laser_scan_filtered', qos_profile=100)

        def filter(data: LaserScan):
            for i in len(data.ranges):
                if data.ranges[i] < 5.0:
                    data.ranges[i] = 9999999.0
            if self.range_len == -1:
                self.range_len = floor(
                    int((data.angle_max - data.angle_min) / data.angle_increment)
                )
            # if len(data.ranges) > self.range_len:
            #     data.ranges = data.ranges[: self.range_len]
            # else:
            #     data.ranges = array(
            #         'f', list(data.ranges) + [0.0] * (self.range_len - len(data.ranges))
            #     )
            data.ranges = data.ranges[: self.range_len]
            filtered.publish(data)

        self.create_subscription(LaserScan, '/laser_scan', filter, qos_profile=100)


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
