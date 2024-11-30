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
```
该程序为主程序，运行一次后即停止