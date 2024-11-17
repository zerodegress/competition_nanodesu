#!/usr/bin/python3
from launch import LaunchDescription
from launch_ros.actions import Node


def generate_launch_description():
    return LaunchDescription(
        [
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='base_link_to_laser_link',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'base_link',
            #         '--child-frame-id',
            #         'laser_link',
            #     ],
            # ),
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='base_link_to_imu_link',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'base_link',
            #         '--child-frame-id',
            #         'imu_link',
            #     ],
            # ),
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='base_link_to_base_link_corrected',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'laser_link',
            #         '--child-frame-id',
            #         'base_link_corrected',
            #     ],
            # ),
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='base_link_corrected_to_base_footprint',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'base_link',
            #         '--child-frame-id',
            #         'base_footprint',
            #     ],
            # ),
        ]
    )
