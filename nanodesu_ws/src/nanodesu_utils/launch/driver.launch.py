#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch_ros.actions import Node, LifecycleNode


def generate_launch_description():
    return LaunchDescription(
        [
            # 摄像头外置了
            # Node(
            #     package='usb_cam',
            #     executable='usb_cam_node_exe',
            #     name='node',
            #     namespace='/usb_cam_0',
            #     parameters=[
            #         {'video_device': '/dev/video0', 'frame_id': 'cam0_link', 'camera_name': 'cam0'}
            #     ],
            # ),
            Node(package='nanodesu_rust', executable='driver_chassis', output='screen'),
            Node(package='nanodesu_rust', executable='driver_imu', output='screen'),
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
