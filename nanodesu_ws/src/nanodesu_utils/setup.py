from setuptools import find_packages, setup

package_name = 'nanodesu_utils'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages', ['resource/' + package_name]),
        ('share/' + package_name, ['package.xml']),
        (
            'share/' + package_name + '/launch',
            [
                'launch/bringup.launch.py',
                'launch/simulation.launch.py',
                'launch/inspect.launch.py',
                'launch/driver.launch.py',
                'launch/mapping_nav.launch.py',
                'launch/nav.launch.py',
                'launch/keepout.launch.py',
                'launch/master.launch.py',
            ],
        ),
        (
            'share/' + package_name + '/params',
            [
                'params/lslidar.yaml',
                'params/slam_toolbox.yaml',
                'params/odom_ekf.yaml',
                'params/nav2.yaml',
                'params/keepout.yaml',
                'params/master.yaml',
                'params/navigation_server.yaml',
            ],
        ),
        ('share/' + package_name + '/rviz', ['rviz/simulation.rviz', 'rviz/inspect.rviz']),
        ('share/' + package_name + '/cartorgrapher', ['cartorgrapher/nanodesu.lua']),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='Li Lefan',
    maintainer_email='lilefan@dlmu.edu.cn',
    description='teleop for nanodesu',
    license='GPL-3.0-or-later',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [
            'teleop = nanodesu_utils.teleop:main',
            'fuck_slam_toolbox = nanodesu_utils.fuck_slam_toolbox:main',
            'correct_imu = nanodesu_utils.correct_imu:main',
            'robot_pose_publisher = nanodesu_utils.robot_pose_publisher:main',
        ],
    },
)
