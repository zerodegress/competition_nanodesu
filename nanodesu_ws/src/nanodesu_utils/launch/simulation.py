#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch.substitutions import Command
from launch.actions import IncludeLaunchDescription
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    return LaunchDescription(
        [
            IncludeLaunchDescription(
                PythonLaunchDescriptionSource(
                    str(
                        get_package_share_path('nanodesu_robot_description')
                        / 'launch'
                        / 'static_transform.py'
                    )
                )
            ),
            Node(
                package='tf2_ros',
                executable='static_transform_publisher',
                name='map_to_baselink',
                namespace='nanodesu_transform',
                arguments=[
                    '--frame-id',
                    'base_link',
                    '--child-frame-id',
                    'map',
                ],
            ),
            Node(
                package='robot_state_publisher',
                executable='robot_state_publisher',
                name='robot_state_publisher',
                output='screen',
                parameters=[
                    {
                        'robot_description': ParameterValue(
                            Command(
                                [
                                    'xacro',
                                    ' ',
                                    str(
                                        get_package_share_path('nanodesu_robot_description')
                                        / 'urdf'
                                        / 'nanodesu.urdf'
                                    ),
                                ]
                            )
                        ),
                    }
                ],
            ),
            Node(
                package='rviz2',
                executable='rviz2',
                output='screen',
                arguments=[
                    '-d',
                    str(get_package_share_path('nanodesu_utils') / 'rviz' / 'simulation.rviz'),
                ],
            ),
        ]
    )
