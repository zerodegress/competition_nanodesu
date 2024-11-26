#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch.substitutions import Command, LaunchConfiguration
from launch.actions import IncludeLaunchDescription, TimerAction
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    map_yaml_file = LaunchConfiguration('map')
    # mask_yaml_file = LaunchConfiguration('mask')

    return LaunchDescription(
        [
            Node(
                package='rviz2',
                executable='rviz2',
                output='screen',
                arguments=[
                    '-d',
                    str(get_package_share_path('nanodesu_utils') / 'rviz' / 'simulation.rviz'),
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
                package='nanodesu_utils',
                executable='robot_pose_publisher',
                output='screen',
            ),
            Node(
                package='nanodesu_rust',
                executable='driver_simulation',
                output='screen',
            ),
            Node(
                package='nanodesu_rust',
                executable='navigation_server',
                output='screen',
            ),
            TimerAction(
                period=5.0,
                actions=[
                    # IncludeLaunchDescription(
                    #     PythonLaunchDescriptionSource(
                    #         str(
                    #             get_package_share_path('nanodesu_utils')
                    #             / 'launch'
                    #             / 'keepout.launch.py'
                    #         )
                    #     ),
                    #     launch_arguments={
                    #         'params_file': str(
                    #             get_package_share_path('nanodesu_utils') / 'params' / 'keepout.yaml'
                    #         ),
                    #         'mask': mask_yaml_file,
                    #         'use_sim_time': 'false',
                    #     }.items(),
                    # ),
                    Node(
                        package='nav2_map_server',
                        executable='map_server',
                        name='map_server',
                        namespace='',
                        output='screen',
                        parameters=[{'use_sim_time': False, 'yaml_filename': map_yaml_file}],
                    ),
                    Node(
                        package='nav2_lifecycle_manager',
                        executable='lifecycle_manager',
                        name='lifecycle_manager_localization',
                        output='screen',
                        parameters=[
                            {'use_sim_time': False},
                            {'autostart': True},
                            {'node_names': ['map_server']},
                        ],
                    ),
                    # IncludeLaunchDescription(
                    #     PythonLaunchDescriptionSource(
                    #         str(
                    #             get_package_share_path('nav2_bringup')
                    #             / 'launch'
                    #             / 'navigation_launch.py'
                    #         )
                    #     ),
                    #     launch_arguments={
                    #         'params_file': str(
                    #             get_package_share_path('nanodesu_utils') / 'params' / 'nav2.yaml'
                    #         ),
                    #         'use_sim_time': 'false',
                    #     }.items(),
                    # ),
                ],
            ),
        ]
    )
