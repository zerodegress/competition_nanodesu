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
# 其余可选参数：
# master_params_file: 主节点参数文件，参考nanodesu_ws/src/nanodesu_utils/params/master.yaml
# nav_params_file: 导航节点参数文件，参考nanodesu_ws/src/nanodesu_utils/params/navigation_server.yaml
```
该程序为主程序，运行一次后即停止

如发生紧急情况，开启一个窗口
```bash
cd nanodesu
./scripts/nanodesu_run_dev.sh bash -c "ros2 topic pub /nanodesu_navigation/stop std_msgs/msg/Empty -1"
```
此为应急停止程序