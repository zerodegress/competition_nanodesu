# ROS2

[ros2](https://ros.org)是下一代机器人操作系统

选择`ROS2`，是因为它胜于前辈`ROS1`：

- 适用于更新的操作系统
- 不再采用集中式的`roscore`来进行通信，而使用分布式的方式来自由通信
- 使用全新的`colcon`构建系统，相较于前辈`catkin`理念更先进、更现代化

虽然ROS2 Eloquent可以在UBUNTU18下运行，但我们为了一个更好的开发体验仍然选择通过容器化方法来运行ROS2 Iron，仅次于Jazzy的LTS的ROS2版本

更多文档参考[官方文档](https://docs.ros.org/en/iron)