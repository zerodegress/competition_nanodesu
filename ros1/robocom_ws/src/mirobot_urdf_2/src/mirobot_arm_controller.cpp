# include <ros/ros.h>
# include <actionlib/server/simple_action_server.h>
# include <control_msgs/FollowJointTrajectoryAction.h>
# include <std_msgs/Float32MultiArray.h>
# include <iostream>
#include <serial/serial.h>
#include <std_msgs/String.h>
#include <std_msgs/Empty.h>
#include <std_msgs/UInt16.h>
#include <std_msgs/Float32.h>
# include <moveit_msgs/RobotTrajectory.h>
# include <mirobot_urdf_2/mirobotPump.h>
#include <unistd.h> 

using namespace std;
// 重命名类型为 Server


typedef actionlib::SimpleActionServer<control_msgs::FollowJointTrajectoryAction> Server;
// 用于存储 moveit 发送出来的轨迹数据
serial::Serial _serial;				// serial object

void execute_callback(const control_msgs::FollowJointTrajectoryGoalConstPtr& goalPtr, Server* moveit_server)
{

	std::string Gcode = "";
	std_msgs::String result;
	char angle0[10];
	char angle1[10];
	char angle2[10];
	char angle3[10];
	char angle4[10];
	char angle5[10];
        int i=0;

    // 1、解析提交的目标值
    int n_joints = goalPtr->trajectory.joint_names.size();
    int n_tra_Points = goalPtr->trajectory.points.size();

    for(i=0; i<n_tra_Points; i++) // 遍历每组路点
    {
	sprintf(angle0, "%.2f", goalPtr->trajectory.points[i].positions[0]*57.296);
	sprintf(angle1, "%.2f", goalPtr->trajectory.points[i].positions[1]*57.296);
	sprintf(angle2, "%.2f", goalPtr->trajectory.points[i].positions[2]*57.296);
	sprintf(angle3, "%.2f", goalPtr->trajectory.points[i].positions[3]*57.296);
	sprintf(angle4, "%.2f", goalPtr->trajectory.points[i].positions[4]*57.296);
	sprintf(angle5, "%.2f", goalPtr->trajectory.points[i].positions[5]*57.296);
	Gcode = (std::string)"M50 G0 X" + angle0 + " Y" + angle1 + " Z" + angle2 + " A" + angle3 + "B" + angle4 + "C" + angle5 + " F3000" + "\r\n";
	ROS_INFO("%s", Gcode.c_str());
	_serial.write(Gcode.c_str());
	result.data = _serial.read(_serial.available());

	i+=3;
	usleep(150000);
    }
	i=n_tra_Points-1;

	sprintf(angle0, "%.2f", goalPtr->trajectory.points[i].positions[0]*57.296);
	sprintf(angle1, "%.2f", goalPtr->trajectory.points[i].positions[1]*57.296);
	sprintf(angle2, "%.2f", goalPtr->trajectory.points[i].positions[2]*57.296);
	sprintf(angle3, "%.2f", goalPtr->trajectory.points[i].positions[3]*57.296);
	sprintf(angle4, "%.2f", goalPtr->trajectory.points[i].positions[4]*57.296);
	sprintf(angle5, "%.2f", goalPtr->trajectory.points[i].positions[5]*57.296);
	Gcode = (std::string)"M50 G0 X" + angle0 + " Y" + angle1 + " Z" + angle2 + " A" + angle3 + "B" + angle4 + "C" + angle5 + " F3000" + "\r\n";
	ROS_INFO("%s", Gcode.c_str());
	_serial.write(Gcode.c_str());
	result.data = _serial.read(_serial.available());

	sprintf(angle0, "%.2f", goalPtr->trajectory.points[i].positions[0]*57.296);
	sprintf(angle1, "%.2f", goalPtr->trajectory.points[i].positions[1]*57.296);
	sprintf(angle2, "%.2f", goalPtr->trajectory.points[i].positions[2]*57.296);
	sprintf(angle3, "%.2f", goalPtr->trajectory.points[i].positions[3]*57.296);
	sprintf(angle4, "%.2f", goalPtr->trajectory.points[i].positions[4]*57.296);
	sprintf(angle5, "%.2f", goalPtr->trajectory.points[i].positions[5]*57.296);
	Gcode = (std::string)"M50 G0 X" + angle0 + " Y" + angle1 + " Z" + angle2 + " A" + angle3 + "B" + angle4 + "C" + angle5 + " F3000" + "\r\n";
	ROS_INFO("%s", Gcode.c_str());
	_serial.write(Gcode.c_str());
	result.data = _serial.read(_serial.available());

	sprintf(angle0, "%.2f", goalPtr->trajectory.points[i].positions[0]*57.296);
	sprintf(angle1, "%.2f", goalPtr->trajectory.points[i].positions[1]*57.296);
	sprintf(angle2, "%.2f", goalPtr->trajectory.points[i].positions[2]*57.296);
	sprintf(angle3, "%.2f", goalPtr->trajectory.points[i].positions[3]*57.296);
	sprintf(angle4, "%.2f", goalPtr->trajectory.points[i].positions[4]*57.296);
	sprintf(angle5, "%.2f", goalPtr->trajectory.points[i].positions[5]*57.296);
	Gcode = (std::string)"M50 G0 X" + angle0 + " Y" + angle1 + " Z" + angle2 + " A" + angle3 + "B" + angle4 + "C" + angle5 + " F3000" + "\r\n";
	ROS_INFO("%s", Gcode.c_str());
	_serial.write(Gcode.c_str());
	result.data = _serial.read(_serial.available());





    moveit_server->setSucceeded();
}

bool toggle_pump(mirobot_urdf_2::mirobotPump::Request& req, mirobot_urdf_2::mirobotPump::Response& res)
    {
        if (req.Status)
            _serial.write("M3 S1000\r\n"); 
        else
            _serial.write("M3 S0\r\n");
        res.Sucess = true;
	return true;
    }
int main(int argc, char *argv[])
{
    ros::init(argc,argv,"moveit_action_server");
    ros::NodeHandle nh;

    // 创建 action 对象(NodeHandle，话题名称，回调函数解析传入的目标值，服务器是否自启动)
    Server moveit_server(nh,"mirobot_arm_controller/follow_joint_trajectory", boost::bind(&execute_callback, _1, &moveit_server), false);
    // 手动启动服务器
    moveit_server.start();
    try//尝试连接机械臂的串口
        {
            _serial.setPort("/dev/KATA");
            _serial.setBaudrate(115200);
            serial::Timeout to = serial::Timeout::simpleTimeout(1000);
            _serial.setTimeout(to);
            _serial.open();
            _serial.write("M50\r\n");
            ROS_INFO_STREAM("Port has been open successfully");
	}
	catch (serial::IOException& e)
	{
            ROS_ERROR_STREAM("Unable to open port");
            return -1;
	}
	
	if (_serial.isOpen())
	{
            ros::Duration(1).sleep();				
            ROS_INFO_STREAM("Attach and wait for commands");
	}
    ros::ServiceServer service = nh.advertiseService("switch_pump_status", toggle_pump);
    ros::spin();
    return 0;
}
