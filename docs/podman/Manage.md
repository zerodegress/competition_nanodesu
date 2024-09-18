# 管理容器

podman对容器的管理操作包括：

- 运行
- 停止
- 删除
- 修改

## 运行

podman使用如下命令来运行容器：

```bash
podman run 容器仓库地址/容器拥有者/容器名称:容器标签 执行命令...
```

例：

```bash
podma run docker.io/osrf/ros:rolling-desktop-full ros2 node list
```

通过这种方式运行的容器，停止后仍然会存在等待再次被运行。

如果需要再次运行某个或者更多容器，例：

```bash
podman start 容器名1 容器名2 ...
```

在使用`podman run`运行容器时，可以附加以下参数：

- `-i`: 以交互模式运行，这样就可以在容器中运行命令等操作
- `-t`：附加伪tty，这样就可以看到容器中的输出
- `--rm`：运行结束后删除容器，而不是保留等待再次执行
- `--name=<NAME>`：为容器命名，而不是随机分配名称
- `--network=<NETWORK>`：指定容器使用的网络，如果设置为`host`则与主机共享网络
- `--pod=<POD>`：指定容器使用的`pod`，位于同一`pod`中的各种容器会共享网络资源
- `--volume=<LOCAL:CONTAINER>`：指定容器挂载的目录，及挂载到容器的位置
- `--env=<ENVNAME>=<ENVVALUE>`：指定容器中环境变量

综上，一般运行容器一般呈以下形式：

```bash
podman run -it --rm --pod=pod --network=host --pod=pod --volume=/home/somebot/:/workspace --env=SOMEENV=SOMEVALUE
```