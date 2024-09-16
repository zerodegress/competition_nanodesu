#!/bin/bash

git pull "$@"
podman build -t nanodesu-dev:latest -f Dockerfile.dev .