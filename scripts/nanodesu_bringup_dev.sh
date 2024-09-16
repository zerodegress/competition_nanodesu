#!/bin/bash

podman run -it --rm \
    --cgroups=disabled \
    --pod=pod \
    --network=host \
    --device=/dev/ttyUSB0:/dev/ttyUSB0 \
    --device=/dev/ttyUSB1:/dev/ttyUSB1 \
    --device=/dev/ttyACM0:/dev/ttyACM0 \
    --volume="$(pwd):/nanodesu" \
    nanodesu-dev:latest \
    bash -c "cd /nanodesu/nanodesu_ws && colcon build; source /nanodesu/nanodesu_ws/install/setup.bash; ros2 launch nanodesu_utils bringup.py"