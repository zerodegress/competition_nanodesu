#!/usr/bin/python3
import rclpy
import sys
import tty
import termios
from rclpy.node import Node
from rclpy.publisher import Publisher
from typing import Tuple

from geometry_msgs.msg import Twist


class Teleop(Node):
    def __init__(self):
        super().__init__('teleop', namespace='nanodesu_utils')
        self.__cmd_vel_pub: Publisher = self.create_publisher(
            msg_type=Twist, topic='/cmd_vel', qos_profile=10
        )
        while True:
            old_settings = termios.tcgetattr(sys.stdin)
            tty.setraw(sys.stdin.fileno())
            cmd = sys.stdin.read(1)
            termios.tcsetattr(sys.stdin, termios.TCSADRAIN, old_settings)
            if cmd == 'n':
                self.set_vel((0.0, 0.0, 0.0))
            elif cmd == 'w':
                self.set_vel((0.5, 0.0, 0.0))
            elif cmd == 's':
                self.set_vel((-0.5, 0.0, 0.0))
            elif cmd == 'a':
                self.set_vel((0.0, 0.5, 0.0))
            elif cmd == 'd':
                self.set_vel((0.0, -0.5, 0.0))
            elif cmd == 'q':
                self.set_vel((0.0, 0.0, 1.0))
            elif cmd == 'e':
                self.set_vel((0.0, 0.0, -1.0))
            else:
                self.set_vel((0.0, 0.0, 0.0))
                exit(0)
            print(cmd)

    def set_vel(self, vel: Tuple[float, float, float]):
        twist = Twist()
        twist.linear.x = vel[0]
        twist.linear.y = vel[1]
        twist.linear.z = 0.0
        twist.angular.x = 0.0
        twist.angular.y = 0.0
        twist.angular.z = vel[2]
        self.__cmd_vel_pub.publish(twist)


def main(args=None):
    rclpy.init(args=args)

    teleop = Teleop()

    rclpy.spin(teleop)

    # Destroy the node explicitly
    # (optional - otherwise it will be done automatically
    # when the garbage collector destroys the node object)
    teleop.destroy_node()
    rclpy.shutdown()


if __name__ == '__main__':
    main()
