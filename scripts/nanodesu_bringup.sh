#!/bin/bash

podman run -it --rm \
    --cgroups=disabled \
    --pod=pod \
    --network=network \
    --device=/dev/ttyUSB0:/dev/ttyUSB0 \
    --device=/dev/ttyUSB1:/dev/ttyUSB1 \
    --device=/dev/ttyACM0:/dev/ttyACM0 \
    nanodesu:latest \
    ros2 launch nanodesu_utils bringup.yaml