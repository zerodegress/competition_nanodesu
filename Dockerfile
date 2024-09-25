ARG DOCKER_REGISTRY=dockerpull.com
ARG DEBIAN_FRONTEND=noninteractive
ARG GITHUB_MIRROR=github.hscsec.cn
ARG GITHUB_USER_CONTENT_MIRROR=raw.staticdn.net

FROM ${DOCKER_REGISTRY}/rust:1.81-bullseye AS rust

FROM ${DOCKER_REGISTRY}/ros:iron

ARG DEBIAN_FRONTEND

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH \
    RUST_VERSION=1.81.0 \
    RUSTUP_DIST_SERVER=https://rsproxy.cn \
    RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup \
    PYPI_INDEX_URL=https://mirrors.tuna.tsinghua.edu.cn/pypi/web/simple

ENV UV_INDEX_URL=${PYPI_INDEX_URL}

COPY dockerfiles/cargo_config.toml "$CARGO_HOME/config.toml"

COPY dockerfiles/ubuntu-sources.list /etc/apt/sources.list

COPY --from=rust /usr/local/rustup /usr/local/rustup
COPY --from=rust /usr/local/cargo /usr/local/cargo

ARG GITHUB_USER_CONTENT_MIRROR
RUN set -eux; \
    apt-get update && apt-get install -y curl gnupg2; \
    curl -sSL "https://$GITHUB_USER_CONTENT_MIRROR/ros/rosdistro/master/ros.key"  -o /usr/share/keyrings/ros-archive-keyring.gpg; \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/ros-archive-keyring.gpg] https://mirrors.tuna.tsinghua.edu.cn/ros2/ubuntu jammy main" | tee /etc/apt/sources.list.d/ros2-latest.list > /dev/null; \
    apt-get update && apt-get install -y \
    python3-colcon-common-extensions;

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

ARG GITHUB_MIRROR
RUN pip3 install "git+https://$GITHUB_MIRROR/colcon/colcon-ros-cargo.git"; \
    pip3 install "git+https://$GITHUB_MIRROR/colcon/colcon-cargo.git";
RUN apt-get update && apt-get install -y libpcap-dev \
    ros-iron-diagnostic-updater \
    ros-iron-navigation2 \
    ros-iron-nav2-bringup;

COPY nanodesu_ws/src /nanodesu/nanodesu_ws/src
COPY Cargo.lock /nanodesu/Cargo.lock
COPY Cargo.toml /nanodesu/Cargo.toml
COPY ./scripts/ros_entrypoint.sh /scripts/ros_entrypoint.sh

RUN apt-get update && apt-get install -y libpcap-dev \
    ros-iron-diagnostic-updater \
    ros-iron-navigation2 \
    ros-iron-nav2-bringup \
    ros-iron-cartographer-ros \
    ros-iron-cartographer-rviz;

RUN set -eux; \
    cd /nanodesu/nanodesu_ws; \
    /ros_entrypoint.sh colcon build;

RUN apt-get update && apt-get install -y ros-iron-pointcloud-to-laserscan;

ENTRYPOINT [ "/scripts/ros_entrypoint.sh" ]
CMD [ "bash" ]
