#!/bin/bash

podman run -it --rm \
    --cgroups=disabled \
    --pod=pod \
    --network=host \
    --device=/dev/ttyUSB0:/dev/ttyUSB0 \
    --device=/dev/imu:/dev/imu \
    --device=/dev/ttyACM0:/dev/ttyACM0 \
    --volume="$(pwd):/nanodesu" \
    --env=DISPLAY=$DISPLAY \
    nanodesu-dev:latest \
    bash -c \
    "source /nanodesu/nanodesu_ws/install/setup.bash; ros2 launch nanodesu_utils driver.launch.py"