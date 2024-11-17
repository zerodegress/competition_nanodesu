from setuptools import find_packages, setup

package_name = 'nanodesu_robot_description'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages', ['resource/' + package_name]),
        ('share/' + package_name, ['package.xml']),
        (
            'share/' + package_name + '/launch',
            ['launch/static_transform.launch.py', 'launch/robot_model.launch.py'],
        ),
        ('share/' + package_name + '/urdf', ['urdf/nanodesu.urdf']),
        ('share/' + package_name + '/meshes', ['meshes/base_link.stl']),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='Li Lefan',
    maintainer_email='lilefan@dlmu.edu.cn',
    description='robot description for nanodesu',
    license='GPL-3.0-or-later',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [],
    },
)
