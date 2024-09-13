# mowen

建图 roslaunch /home/mowen/newznzc_ws/src/gmapping.launch
导航 roslaunch /home/mowen/newznzc_ws/src/nav777.launch



roslaunch nav_demo /home/mowen/newznzc_ws/src/nav777.launch   #导航开启
roslaunch ultraarm_communication communication_service.launch  #开机械臂
roslaunch usb_cam usb_cam-test.launch #开相机
rosrun  car_bringup newt.py #开底盘通信


另开窗口
cd PaddleDetection
conda activate
source vision_opencv_ws/install/setup.bash
python3 zxl.py


python /home/mowen/newznzc_ws/src/grab/scripts/demo.py

