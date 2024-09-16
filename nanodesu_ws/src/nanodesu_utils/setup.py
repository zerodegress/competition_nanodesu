from setuptools import find_packages, setup

package_name = 'nanodesu_utils'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages', ['resource/' + package_name]),
        (
            'share/' + package_name,
            ['package.xml', 'launch/bringup.py', 'params/lslidar.yaml', 'urdf/nanodesu.urdf'],
        ),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='Li Lefan',
    maintainer_email='lilefan@dlmu.edu.cn',
    description='teleop for nanodesu',
    license='GPL-3.0-or-later',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': ['teleop = nanodesu_utils.teleop:main'],
    },
)
