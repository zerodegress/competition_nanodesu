#!/bin/bash

git pull "$@"
podman build -t nanodesu-dev:latest -f Dockerfile.dev .

mkdir -p .cargo/registry .cargo/git

podman run -it --rm \
    --cgroups=disabled \
    --pod=pod \
    --network=host \
    --device=/dev/ttyUSB0:/dev/ttyUSB0 \
    --device=/dev/ttyUSB1:/dev/ttyUSB1 \
    --device=/dev/ttyACM0:/dev/ttyACM0 \
    --volume="$(pwd):/nanodesu" \
    --volume="$(pwd)/.cargo/registry:/usr/local/cargo/registry" \
    --volume="$(pwd)/.cargo/git:/usr/local/cargo/git" \
    nanodesu-dev:latest \
    bash -c "source /nanodesu/nanodesu_ws/install/setup.bash;cd /nanodesu/nanodesu_ws && colcon build --event-handlers console_direct+;"