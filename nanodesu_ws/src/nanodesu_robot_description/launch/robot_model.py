#!/usr/bin/python3
from launch import LaunchDescription
from launch_ros.actions import Node
from ament_index_python.packages import get_package_share_path
from launch.substitutions import Command
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    return LaunchDescription(
        [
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
        ]
    )
