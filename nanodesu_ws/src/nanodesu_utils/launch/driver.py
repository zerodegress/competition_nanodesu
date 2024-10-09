#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch_ros.actions import Node, LifecycleNode


def generate_launch_description():
    return LaunchDescription(
        [
            Node(
                package='usb_cam',
                executable='usb_cam_node_exe',
                name='usb_cam_0',
                parameters=[
                    ('video_device', '/dev/video0'),
                    ('frame_id', 'cam_0'),
                    ('camera_name', 'cam_0'),
                ],
            ),
            Node(package='nanodesu_driver', executable='chassis', output='screen'),
            Node(package='nanodesu_driver', executable='imu', output='screen'),
            LifecycleNode(
                package='lslidar_driver',
                executable='lslidar_driver_node',
                name='lslidar_driver_node',
                output='screen',
                emulate_tty=True,
                namespace='',
                parameters=[
                    str(get_package_share_path('nanodesu_utils') / 'params' / 'lslidar.yaml')
                ],
            ),
        ]
    )
