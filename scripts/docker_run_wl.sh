#!/bin/bash

docker run -it --rm \
           -e XDG_RUNTIME_DIR=/tmp \
           -e "WAYLAND_DISPLAY=$WAYLAND_DISPLAY" \
           -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/tmp/$WAYLAND_DISPLAY" \
           -e QT_QPA_PLATFORM=wayland "$1" "${@:2}"