#!/usr/bin/python3
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node, LifecycleNode
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription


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
                        / 'static_transform.py'
                    )
                )
            ),
            IncludeLaunchDescription(
                PythonLaunchDescriptionSource(
                    str(
                        get_package_share_path('nanodesu_robot_description')
                        / 'launch'
                        / 'robot_model.py'
                    )
                )
            ),
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='odom_to_base_footprint',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'odom',
            #         '--child-frame-id',
            #         'base_footprint',
            #     ],
            # ),
            # Node(
            #     package='tf2_ros',
            #     executable='static_transform_publisher',
            #     name='base_link_to_base_footprint',
            #     namespace='nanodesu_transform',
            #     arguments=[
            #         '--frame-id',
            #         'base_link',
            #         '--child-frame-id',
            #         'base_footprint',
            #     ],
            # ),
            # Node(package='nanodesu_driver', executable='chassis', output='screen'),
            # Node(package='nanodesu_driver', executable='imu', output='screen'),
            # Node(
            #     package='rf2o_laser_odometry',
            #     executable='rf2o_laser_odometry_node',
            #     name='rf2o_laser_odometry_node',
            #     # output='screen', # 太吵了
            #     parameters=[
            #         {'odom_topic': '/odom_raw'},
            #         {'publish_tf': False},
            #         {'base_frame_id': 'laser_link'},
            #         {'odom_frame_id', 'odom'},
            #         {'init_pose_from_topic': ''},
            #         {'freq': 20.0},
            #         {'verbose': False},
            #         {
            #             'laser_scan_topic': '/laser_scan_filtered',
            #         },
            #     ],
            #     arguments=['--ros-args', '--log-level', 'ERROR'],
            # ),
            # Node(
            #     package='robot_localization',
            #     executable='ekf_node',
            #     name='ekf_filter_node',
            #     output='screen',
            #     parameters=[
            #         str(get_package_share_path('nanodesu_utils') / 'params' / 'odom_ekf.yaml'),
            #         {'use_sim_time': False},
            #     ],
            #     remappings=[('/odometry/filtered', '/odom')],
            # ),
            # Node(
            #     package='nanodesu_utils',
            #     executable='fuck_slam_toolbox',
            #     output='screen',
            #     namespace='nanodesu_utils',
            # ),
            # LifecycleNode(
            #     package='lslidar_driver',
            #     executable='lslidar_driver_node',
            #     name='lslidar_driver_node',
            #     output='screen',
            #     emulate_tty=True,
            #     namespace='',
            #     parameters=[
            #         str(get_package_share_path('nanodesu_utils') / 'params' / 'lslidar.yaml')
            #     ],
            # ),
            # IncludeLaunchDescription(
            #     PythonLaunchDescriptionSource(
            #         str(
            #             get_package_share_path('slam_toolbox') / 'launch' / 'online_async_launch.py'
            #         )
            #     ),
            #     launch_arguments={
            #         'slam_params_file': str(
            #             get_package_share_path('nanodesu_utils') / 'params' / 'slam_toolbox.yaml'
            #         ),
            #         'use_sim_time': 'false',
            #     }.items(),
            # ),
            # IncludeLaunchDescription(
            #     PythonLaunchDescriptionSource(
            #         str(get_package_share_path('nav2_bringup') / 'launch' / 'navigation_launch.py')
            #     ),
            #     launch_arguments={
            #         'params_file': str(
            #             get_package_share_path('nanodesu_utils') / 'params' / 'nav2.yaml'
            #         ),
            #         'use_sim_time': 'false',
            #     }.items(),
            # ),
            # Node(
            #     package='cartographer_ros',
            #     executable='cartographer_node',
            #     arguments=[
            #         '-configuration_directory',
            #         str(get_package_share_path('nanodesu_utils') / 'cartorgrapher'),
            #         '-configuration_basename',
            #         'nanodesu.lua',
            #     ],
            #     remappings=[('scan', 'laser_scan')],
            #     output='screen',
            # ),
            # Node(
            #     package='cartographer_ros',
            #     executable='cartographer_occupancy_grid_node',
            #     parameters=[{'use_sim_time': False}, {'resolution': 0.05}],
            # ),
        ]
    )
