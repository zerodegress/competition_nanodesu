#!/usr/bin/python3
from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch_ros.actions import Node, LifecycleNode
import os


def generate_launch_description():
    driver_chassis_node = Node(
        package='nanodesu_driver',
        executable='chassis',
    )

    lslidar_driver_params = os.path.join(
        get_package_share_directory('nanodesu_utils'), 'params', 'lslidar.yaml'
    )

    lslidar_driver_node = LifecycleNode(
        package='lslidar_driver',
        executable='lslidar_driver_node',
        name='lslidar_driver_node',
        output='screen',
        emulate_tty=True,
        namespace='',
        parameters=[lslidar_driver_params],
    )

    return LaunchDescription([driver_chassis_node, lslidar_driver_node])
