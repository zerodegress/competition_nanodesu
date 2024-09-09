#!/bin/bash
xhost +

docker run -it --rm \
    --env=LOCAL_USER_ID="$(id -u)" \
    -v /tmp/.X11-unix:/tmp/.X11-unix:ro \
    -e "DISPLAY=$DISPLAY" "$1" "${@:2}"