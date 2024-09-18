#!/usr/bin/python3
import rclpy
from rclpy.node import Node

from sensor_msgs.msg import Imu


class CorrectImu(Node):
    def __init__(self):
        def correct(data: Imu):
            pass

        self.create_subscription(
            Imu,
            '/imu_raw',
        )


def main():
    correct_imu = CorrectImu()

    rclpy.spin(correct_imu)

    correct_imu.destroy_node()
    rclpy.shutdown()


if __name__ == '__main__':
    main()
