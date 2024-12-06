#!/usr/bin/python3
from math import pi
from ament_index_python.packages import get_package_share_path
from launch import LaunchDescription
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node, LifecycleNode
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription, GroupAction, TimerAction
from launch.conditions import IfCondition
from launch.substitutions import EqualsSubstitution, LaunchConfiguration, NotEqualsSubstitution


def generate_launch_description():
    map_declare = DeclareLaunchArgument(
        name='map',
        default_value='/maps/map.yaml',
        description='Absolute path to map file',
    )
    enable_simulation_declare = DeclareLaunchArgument(
        name='enable_simulation',
        default_value='false',
        description='use simulation',
    )
    enable_driver_declare = DeclareLaunchArgument(
        name='enable_driver',
        default_value='false',
        description='use driver',
    )
    inspect_declare = DeclareLaunchArgument(
        name='inspect',
        default_value='false',
        description='use inspect',
    )
    api_base_url_declare = DeclareLaunchArgument(
        name='api_base_url',
        default_value='http://localhost:2333',
        description='api server base url',
    )
    run_master_declare = DeclareLaunchArgument(
        name='run_master', default_value='false', description='run master immediately'
    )
    nav_params_file_declare = DeclareLaunchArgument(
        name='nav_params_file', default_value='', description='params_file'
    )
    master_params_file_declare = DeclareLaunchArgument(
        name='master_params_file', default_value='', description='params_file'
    )

    map = LaunchConfiguration('map')
    enable_simulation = LaunchConfiguration('enable_simulation')
    enable_driver = LaunchConfiguration('enable_driver')
    inspect = LaunchConfiguration('inspect')
    api_base_url = LaunchConfiguration('api_base_url')
    run_master = LaunchConfiguration('run_master')
    nav_params_file = LaunchConfiguration('nav_params_file')
    master_params_file = LaunchConfiguration('master_params_file')

    return LaunchDescription(
        [
            map_declare,
            enable_simulation_declare,
            enable_driver_declare,
            inspect_declare,
            api_base_url_declare,
            run_master_declare,
            nav_params_file_declare,
            master_params_file_declare,
            Node(
                condition=IfCondition(EqualsSubstitution(inspect, 'true')),
                package='rviz2',
                executable='rviz2',
                output='screen',
                arguments=[
                    '-d',
                    str(get_package_share_path('nanodesu_utils') / 'rviz' / 'inspect.rviz'),
                ],
            ),
            IncludeLaunchDescription(
                condition=IfCondition(EqualsSubstitution(enable_driver, 'true')),
                launch_description_source=PythonLaunchDescriptionSource(
                    str(get_package_share_path('nanodesu_utils') / 'launch' / 'driver.launch.py')
                ),
            ),
            GroupAction(
                condition=IfCondition(EqualsSubstitution(enable_simulation, 'true')),
                actions=[
                    Node(
                        package='nanodesu_rust',
                        executable='driver_simulation',
                        output='screen',
                    ),
                    TimerAction(
                        period=5.0,
                        actions=[
                            Node(
                                package='nav2_map_server',
                                executable='map_server',
                                name='map_server',
                                namespace='',
                                output='screen',
                                parameters=[{'use_sim_time': False, 'yaml_filename': map}],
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
                        ],
                    ),
                ],
            ),
            GroupAction(
                condition=IfCondition(NotEqualsSubstitution(enable_simulation, 'true')),
                actions=[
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
                                'range_min': 0.3,
                                'range_max': 200.0,
                                'use_inf': True,
                                'inf_epsilon': 1.0,
                                'use_sim_time': False,
                            }
                        ],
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
                            {'freq': 20.0},
                            {'verbose': True},
                            {
                                'laser_scan_topic': '/laser_scan_filtered',
                                'use_sim_time': False,
                            },
                        ],
                        arguments=['--ros-args', '--log-level', 'ERROR'],  # 太吵了+1
                    ),
                    Node(
                        package='nanodesu_utils',
                        executable='fuck_slam_toolbox',
                    ),
                    Node(
                        package='robot_localization',
                        executable='ekf_node',
                        name='ekf_filter_node',
                        output='screen',
                        parameters=[
                            str(
                                get_package_share_path('nanodesu_utils')
                                / 'params'
                                / 'odom_ekf.yaml'
                            ),
                            {'use_sim_time': False},
                        ],
                        remappings=[('/odometry/filtered', '/odom')],
                    ),
                    TimerAction(
                        period=5.0,
                        actions=[
                            IncludeLaunchDescription(
                                PythonLaunchDescriptionSource(
                                    str(
                                        get_package_share_path('nav2_bringup')
                                        / 'launch'
                                        / 'localization_launch.py'
                                    )
                                ),
                                launch_arguments={
                                    'params_file': str(
                                        get_package_share_path('nanodesu_utils')
                                        / 'params'
                                        / 'nav2.yaml'
                                    ),
                                    'use_sim_time': 'false',
                                    'map': map,
                                }.items(),
                            ),
                        ],
                    ),
                ],
            ),
            Node(
                package='nanodesu_utils',
                executable='robot_pose_publisher',
                output='screen',
            ),
            Node(
                package='nanodesu_rust',
                executable='navigation_server',
                output='screen',
                parameters=[
                    str(
                        get_package_share_path('nanodesu_utils')
                        / 'params'
                        / 'navigation_server.yaml'
                    )
                    if nav_params_file == ''
                    else nav_params_file
                ],
            ),
            Node(
                package='nanodesu_rust',
                executable='recognize_server',
                output='screen',
                parameters=[{'base_url': api_base_url}],
            ),
            Node(
                package='nanodesu_rust',
                executable='playsound_server',
                output='screen',
                parameters=[{'base_url': api_base_url}],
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
            TimerAction(
                period=10.0,
                actions=[
                    Node(
                        condition=IfCondition(EqualsSubstitution(run_master, 'true')),
                        package='nanodesu_rust',
                        executable='master',
                        output='screen',
                        parameters=[
                            str(get_package_share_path('nanodesu_utils') / 'params' / 'master.yaml')
                            if master_params_file == ''
                            else master_params_file
                        ],
                    ),
                ],
            ),
        ]
    )
