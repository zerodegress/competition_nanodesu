#include <string>
#include <ros/ros.h>
#include <serial/serial.h>
#include <std_msgs/String.h>
#include <std_msgs/Empty.h>
#include <std_msgs/UInt16.h>
#include <std_msgs/Float32.h>
#include <sensor_msgs/JointState.h>
#include "MirobotType.h"




serial::Serial _serial;				// serial object

int GetPose(Pose *pose)
{
    _serial.write("?\n");
    ros::Duration(0.1).sleep();
    std::stringstream ss;
    if(_serial.available()){ 
            //ROS_INFO("Reading from serial port:\n"); 
            std_msgs::String result; 
            result.data = _serial.read(_serial.available()); 
            //result.data[1];
            ROS_INFO("Reading num: %d",result.data.size());
            if(result.data[result.data.size()-1] == '\n')//check the last char ,if it is \n,the command is complate
                {
                    
                    std_msgs::String info;
                    ss << result;
                    info.data = ss.str();
                    ROS_INFO("Complete information:%s",info.data.c_str());
                    ss.str("");//use this method to clear ss!
                    
                    //read_pub.publish(info); 
                    int rem1,rem2;
                    rem1 = info.data.find('<') + 1; 
                                switch (info.data[rem1])
                                {
                                case 'I':
                                    pose->state = Idle;
                                    break;
                                case 'H':
                                    pose->state = Home;
                                    break;
                                case 'A':
                                    pose->state = Alarm;
                                    //ROS_INFO("Alarm!!!!");
                                    break;
                                default:
                                    pose->state = Unknow;
                                    break;
                                }
                    rem2 = info.data.find("(ABCDXYZ)",rem1) + 10; //第一个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第一个浮点数的最后一个数字位置
                               
                    std_msgs::String temp1;
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[3] = atof(temp1.data.c_str());//joint A

                    rem2 = rem1 + 2;//第二个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第二个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[4] = atof(temp1.data.c_str());//joint B

                    rem2 = rem1 + 2;//第3个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第3个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[5] = atof(temp1.data.c_str());//joint C

                    rem2 = rem1 + 2;//第4个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第4个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[6] = atof(temp1.data.c_str());//joint D

                    rem2 = rem1 + 2;//第5个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第5个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[0] = atof(temp1.data.c_str());//joint X

                    rem2 = rem1 + 2;//第6个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第5个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[1] = atof(temp1.data.c_str());//joint Y

                    rem2 = rem1 + 2;//第7个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第7个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->jointAngle[2] = atof(temp1.data.c_str());//joint Z

                    //第二组数值，位姿
                    rem2 = info.data.find("(XYZ RxRyRz)",rem1) + 13; //第一个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第一个浮点数的最后一个数字位置

                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->x = atof(temp1.data.c_str());//X

                    rem2 = rem1 + 2;//第二个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第二个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->y = atof(temp1.data.c_str());//Y

                    rem2 = rem1 + 2;//第3个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第3个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->z = atof(temp1.data.c_str());//Z

                    rem2 = rem1 + 2;//第4个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第4个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->a = atof(temp1.data.c_str());//A

                    rem2 = rem1 + 2;//第5个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第5个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->b = atof(temp1.data.c_str());//B

                    rem2 = rem1 + 2;//第6个浮点数的第一个数字位置
                    rem1 = info.data.find(',',rem2) - 1;//第5个浮点数的最后一个数字位置
                    temp1.data = info.data.substr(rem2,rem1 - rem2 +1);
                    pose->c = atof(temp1.data.c_str());//C

                    return GetPoseSuccess;
                    
                        
                }
                else
                {
                    ss << result;
                    if(ss.str().size() > 500)//if ss is too long and still not have \n ,we should abandon it
                        {
                            ss.str("");
                        }
                }
            
        } 
    return GetPoseFail;
}



Pose res,pose;
int c;
int main(int argc, char** argv)
{	
	ros::init(argc, argv, "mirobot_pub_node");//初始化，节点名称 "Mirobot_write_node"
	ros::NodeHandle nh;
	ros::Publisher joint_pub = nh.advertise<sensor_msgs::JointState>("/joint_states", 1);
	ros::Rate loop_rate(15);//指定了频率为15Hz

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
		_serial.write("$H\n");
	while (ros::ok())
	{
		ros::spinOnce();
		c = GetPose(&pose);
		if (c == GetPoseSuccess) 
		{
			sensor_msgs::JointState joint_state;
			joint_state.header.stamp = ros::Time::now();
			joint_state.name.resize(6);
			joint_state.position.resize(6);
			joint_state.name[0] = "joint1";
			joint_state.position[0] = pose.jointAngle[0]* pi / 180;
			joint_state.name[1] = "joint2";
			joint_state.position[1] = pose.jointAngle[1]* pi / 180;
			joint_state.name[2] = "joint3";
			joint_state.position[2] = pose.jointAngle[2]* pi / 180;
			joint_state.name[3] = "joint4";
			joint_state.position[3] = pose.jointAngle[3]* pi / 180;
			joint_state.name[4] = "joint5";
			joint_state.position[4] = pose.jointAngle[4]* pi / 180;
			joint_state.name[5] = "joint6";
			joint_state.position[5] = pose.jointAngle[5]* pi / 180;
			joint_pub.publish(joint_state);

		}
		loop_rate.sleep();
	}
	
	return 0;
}


