#!/bin/bash

git pull "$@"
podman build -t nanodesu:latest .