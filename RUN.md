# 运行

开启一个窗口
```bash
cd nanodesu
./scripts/nanodesu_driver_dev.sh
```

开启一个窗口
```bash
cd ImgRecoServer
source .venv/bin/activate
python3 app/main.py
```

开启一个窗口
```bash
cd nanodesu
./scripts/nanodesu_run_dev.sh bash -c "source /nanodesu/nanodesu_ws/install/setup.bash; ros2 launch nanodesu_utils master.launch.py map:=/nanodesu/maps/ground2.mod1.yaml run_master:=true"
# 参数解释：
# map：指定地图文件
# run_master:启动主程序节点
# master_params_file: 主节点参数文件，参考nanodesu_ws/src/nanodesu_utils/params/master.yaml
# nav_params_file: 导航节点参数文件，参考nanodesu_ws/src/nanodesu_utils/params/navigation_server.yaml
# api_base_url: 指定api服务器地址，如http://mowen.bit:2333/
# inspect: 是否打开rviz2
# enable_driver：同时启动驱动（存在一些问题，不建议使用）
```
该程序为主程序，运行一次后即停止

如发生紧急情况，开启一个窗口
```bash
cd nanodesu
./scripts/nanodesu_run_dev.sh bash -c "ros2 topic pub /nanodesu_navigation/stop std_msgs/msg/Empty -1"
```
此为应急停止程序

如需要获取机器人坐标

```bash
cd nanodesu
./scripts/nanodesu_run_dev.sh bash -c "ros2 topic echo /robot_pose"
```

启用ROS2 FastDDS Discovery Server
新建一个窗口，运行：
```bash
fastdds discovery -i 1 -l 127.0.0.1 -p 11811
```

需要可以通过发现服务器发现的节点需要导出如下环境变量：
```bash
export ROS_DISCOVERY_SERVER=127.0.0.1:11811
```

地址可以不局限于127.0.0.1