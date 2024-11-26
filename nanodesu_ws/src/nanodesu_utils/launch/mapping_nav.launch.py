#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch.actions import TimerAction
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription
from math import pi


def generate_launch_description():
    return LaunchDescription(
        [
            DeclareLaunchArgument(
                name='model',
                default_value=str(
                    get_package_share_path('nanodesu_utils') / 'urdf' / 'nanodesu.urdf'
                ),
                description='Absolute path to robot urdf file',
            ),
            IncludeLaunchDescription(
                PythonLaunchDescriptionSource(
                    str(
                        get_package_share_path('nanodesu_robot_description')
                        / 'launch'
                        / 'robot_model.launch.py'
                    )
                )
            ),
            Node(
                package='pointcloud_to_laserscan',
                executable='pointcloud_to_laserscan_node',
                remappings=[
                    ('cloud_in', '/laser_point_cloud2'),
                    ('scan', '/laser_scan_as_filtered'),
                ],
                parameters=[
                    {
                        'target_frame': 'laser_link',
                        'transform_tolerance': 0.01,
                        'min_height': 0.0,
                        'max_height': 1.0,
                        'angle_min': -pi,  # 0
                        'angle_max': pi,  # 2 * pi
                        'angle_increment': 2.0 * pi / 360.0,  # M_PI/360.0
                        'scan_time': 0.0,
                        'range_min': 0.4,
                        'range_max': 200.0,
                        'use_inf': True,
                        'inf_epsilon': 1.0,
                        'use_sim_time': False,
                    }
                ],
            ),
            # Node(
            #     package='laser_filters',
            #     executable='scan_to_scan_filter_chain',
            #     parameters=[{'use_sim_time': False}],
            #     remappings=[('scan', '/laser_scan'), ('scan_filtered', '/laser_scan_filtered')],
            # ),
            Node(
                package='nanodesu_utils',
                executable='fuck_slam_toolbox',
            ),
            Node(
                # 这个节点会输出： [WARNING] [launch_ros.actions.node]: Parameter file path is not a file: odomodom_frame_id，原因不明
                package='rf2o_laser_odometry',
                executable='rf2o_laser_odometry_node',
                name='rf2o_laser_odometry_node',
                # output='screen', # 太吵了
                parameters=[
                    {'odom_topic': '/odom_raw'},
                    {'publish_tf': False},
                    {'base_frame_id': 'base_link'},
                    {'odom_frame_id', 'odom'},
                    {'init_pose_from_topic': ''},
                    {'freq': 30.0},
                    {'verbose': True},
                    {
                        'laser_scan_topic': '/laser_scan_filtered',
                        'use_sim_time': False,
                    },
                ],
                arguments=['--ros-args', '--log-level', 'ERROR'],  # 太吵了+1
            ),
            Node(
                package='robot_localization',
                executable='ekf_node',
                name='ekf_filter_node',
                output='screen',
                parameters=[
                    str(get_package_share_path('nanodesu_utils') / 'params' / 'odom_ekf.yaml'),
                    {'use_sim_time': False},
                ],
                remappings=[('/odometry/filtered', '/odom')],
            ),
            IncludeLaunchDescription(
                PythonLaunchDescriptionSource(
                    str(
                        get_package_share_path('slam_toolbox') / 'launch' / 'online_async_launch.py'
                    )
                ),
                launch_arguments={
                    'slam_params_file': str(
                        get_package_share_path('nanodesu_utils') / 'params' / 'slam_toolbox.yaml'
                    ),
                    'use_sim_time': 'false',
                }.items(),
            ),
            # TimerAction(
            #     period=10.0,
            #     actions=[
            #         IncludeLaunchDescription(
            #             PythonLaunchDescriptionSource(
            #                 str(
            #                     get_package_share_path('nav2_bringup')
            #                     / 'launch'
            #                     / 'navigation_launch.py'
            #                 )
            #             ),
            #             launch_arguments={
            #                 'params_file': str(
            #                     get_package_share_path('nanodesu_utils') / 'params' / 'nav2.yaml'
            #                 ),
            #                 'use_sim_time': 'false',
            #             }.items(),
            #         ),
            #     ],
            # ),
            # Node(
            #     package='odom_to_tf_ros2',
            #     executable='odom_to_tf',
            #     name='odom_pub',
            #     parameters=[
            #         {'odom_topic': '/odom_raw'},
            #     ],
            # ),
            # TimerAction(
            #     period=30.0,
            #     actions=[
            #         # TimerAction(
            #         #     period=5.0,
            #         #     actions=[
            #         #         IncludeLaunchDescription(
            #         #             PythonLaunchDescriptionSource(
            #         #                 str(
            #         #                     get_package_share_path('nav2_bringup')
            #         #                     / 'launch'
            #         #                     / 'navigation_launch.py'
            #         #                 )
            #         #             ),
            #         #             launch_arguments={
            #         #                 'params_file': str(
            #         #                     get_package_share_path('nanodesu_utils')
            #         #                     / 'params'
            #         #                     / 'nav2.yaml'
            #         #                 ),
            #         #                 'use_sim_time': 'false',
            #         #             }.items(),
            #         #         ),
            #         #     ],
            #         # ),
            #     ],
            # ),
        ]
    )
