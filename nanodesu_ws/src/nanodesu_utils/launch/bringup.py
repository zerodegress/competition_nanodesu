#!/usr/bin/python3
from launch import LaunchDescription
from launch_ros.actions import Node

def generate_launch_description():
    driver_chassis_node = Node(
        package='nanodesu_driver',
        executable='chassis',
    )

    return LaunchDescription([
        driver_chassis_node
    ])

