ARG DOCKER_REGISTRY=dockerpull.com
ARG DEBIAN_FRONTEND=noninteractive
ARG GITHUB_IMAGE=github.hscsec.cn
ARG USER=nanodesu

FROM ${DOCKER_REGISTRY}/rust:1.81-bullseye AS rust

FROM ${DOCKER_REGISTRY}/osrf/ros:iron-desktop-full

ARG DEBIAN_FRONTEND

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH \
    RUST_VERSION=1.81.0 \
    RUSTUP_DIST_SERVER=https://rsproxy.cn \
    RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup \
    PYPI_INDEX_URL=https://mirrors.tuna.tsinghua.edu.cn/pypi/web/simple

ENV UV_INDEX_URL=${PYPI_INDEX_URL}

COPY ./cargo_config.toml "$CARGO_HOME/config.toml"

COPY ./ubuntu-sources.list /etc/apt/sources.list

COPY --from=rust /usr/local/rustup /usr/local/rustup
COPY --from=rust /usr/local/cargo /usr/local/cargo

RUN set -eux; \
    apt-get update && apt-get install -y curl gnupg2; \
    curl -sSL https://raw.githubusercontent.com/ros/rosdistro/master/ros.key  -o /usr/share/keyrings/ros-archive-keyring.gpg; \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/ros-archive-keyring.gpg] https://mirrors.tuna.tsinghua.edu.cn/ros2/ubuntu jammy main" | tee /etc/apt/sources.list.d/ros2-latest.list > /dev/null; \
    apt-get update && apt-get install -y python3-colcon-common-extensions;

RUN set -eux; \
    rustup component add clippy;

COPY --from=ghcr.io/astral-sh/uv:latest /uv /usr/bin/uv

RUN apt-get update && apt-get install -y \
    clangd \
    curl \
    git \
    libclang-dev \
    python3-pip \
    tmux

RUN pip3 config set global.index-url "${PYPI_INDEX_URL}"

RUN cargo install cargo-ament-build;

ARG GITHUB_IMAGE
RUN pip3 install "git+https://$GITHUB_IMAGE/colcon/colcon-ros-cargo.git"; \
    pip3 install "git+https://$GITHUB_IMAGE/colcon/colcon-cargo.git";

ARG USER
RUN useradd -m -s /bin/bash ${USER}; \
    usermod -aG sudo ${USER}; \
    echo "${USER} ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/newroot; \
    chown -R zerodegress /usr/local/rustup; \
    chown -R zerodegress /usr/local/cargo;

USER ${USER}

RUN echo "source /opt/ros/iron/setup.bash" >> ~/.bashrc

WORKDIR /workspace