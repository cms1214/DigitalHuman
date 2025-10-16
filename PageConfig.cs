using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Generic;
using UnityEngine;

public class ElementConfigConverter : JsonConverter
{
    public override bool CanConvert(Type objectType)
    {
        return objectType == typeof(ElementConfig);
    }

    public override object ReadJson(JsonReader reader, Type objectType, object existingValue, JsonSerializer serializer)
    {
        JObject jsonObject = JObject.Load(reader);

        // 如果正在反序列化 PageConfig，特殊处理该 JSON
        if (objectType == typeof(PageConfig))
        {
            PageConfig pageConfig = new PageConfig();

            // 处理属性 setIP
            if (jsonObject.ContainsKey("setIP"))
            {
                pageConfig.setIP = jsonObject["setIP"].ToString();
            }

            // 处理属性 ID
            if (jsonObject.ContainsKey("projectId"))
            {
                pageConfig.projectId = jsonObject["projectId"].ToString();
            }

            // 处理screenwidth
            if (jsonObject.ContainsKey("screenwidth"))
            {
                pageConfig.screenwidth = jsonObject["screenwidth"].ToString();
            }

            // 处理screenheight
            if (jsonObject.ContainsKey("screenheight"))
            {
                pageConfig.screenheight = jsonObject["screenheight"].ToString();
            }

            // 处理mainpage
            if (jsonObject.ContainsKey("mainpage"))
            {
                pageConfig.mainpage = (int)jsonObject["mainpage"];
            }


            // 处理userId
            if (jsonObject.ContainsKey("userId"))
            {
                pageConfig.userId = jsonObject["userId"].ToString();
            }

            // 处理数字人配置属性
            if (jsonObject.ContainsKey("digitalHuman"))
            {
                JObject digitalHumanObject = jsonObject["digitalHuman"] as JObject;
                if (digitalHumanObject != null)
                {
                    pageConfig.digitalHuman = new DigitalHumanConfig();
                    serializer.Populate(digitalHumanObject.CreateReader(), pageConfig.digitalHuman);
                }
            }

            // 处理页面列表
            if (jsonObject.ContainsKey("pages"))
            {
                JArray pagesArray = jsonObject["pages"] as JArray;
                if (pagesArray != null)
                {
                    pageConfig.data = new Page[pagesArray.Count];
                    for (int i = 0; i < pagesArray.Count; i++)
                    {
                        JObject pageObject = pagesArray[i] as JObject;
                        if (pageObject != null)
                        {
                            Page page = new Page();
                            serializer.Populate(pageObject.CreateReader(), page);
                            pageConfig.data[i] = page;
                        }
                    }
                }
            }

            return pageConfig;
        }

        // 如果正在反序列化 ElementConfig，根据类型创建相应元素
        if (objectType == typeof(ElementConfig))
        {
            string elementType = jsonObject["type"].ToString();

            ElementConfig elementConfig;
            switch (elementType)
            {
                case "button":
                    elementConfig = new ButtonConfig();
                    break;
                case "image":
                    elementConfig = new ImageConfig();
                    break;
                case "text":
                    elementConfig = new TextConfig();
                    break;
                case "video":
                    elementConfig = new VideoConfig();
                    break;
                default:
                    throw new Exception("Unknown element type: " + elementType);
            }

            serializer.Populate(jsonObject.CreateReader(), elementConfig);
            return elementConfig;
        }

        throw new Exception("Unsupported object type: " + objectType);
    }
    public override void WriteJson(JsonWriter writer, object value, JsonSerializer serializer)
    {
        throw new NotImplementedException();
    }
}

[Serializable]
public class PageConfig
{
    public string setIP;//设置本地IP地址
    public string projectId; // 项目 ID
    public string userId; //
    public int mainpage;
    public string screenwidth;
    public string screenheight;
    public DigitalHumanConfig digitalHuman; // 数字人配置
    public Page[] data; // 页面列表
}

[Serializable]
public class Page
{
    public string name; // 页面名称
    public DigitalHumanConfig digitalHuman; // 数字人配置
    public BackgroundConfig background; // 页面背景配置
    public ElementConfig[] elements; // 页面元素列表
}

[Serializable]
public class BackgroundConfig
{
    public string imageURL; // 背景图片资源路径
}

[Serializable]
public class ElementConfig
{
    public string type; // 元素类型：button、image、text、chatpanelimage等
    public string name; // 元素名称
    public Position position; // 元素位置
    public Size size; // 元素尺寸
}

[Serializable]
public class ButtonConfig : ElementConfig
{
    public string color; // 按钮的默认颜色
    public string spriteURL; // 按钮的默认图片资源路径
    public string pressedSpriteURL; // 按钮按下状态的图片资源路径
    public string actionType; // 按钮的点击事件类型
    public DeviceConfig[] devices; // 设备配置
    public string targetPageId; // 目标页面 ID，用于导航功能
    public ButtonTextConfig text; // 按钮文本配置
    public float cooldownSeconds = 0.5f; // 每个设备操作冷却时间

}

[Serializable]
public class ImageConfig : ElementConfig
{
    public string imageURL; // 图片资源路径
    public string imageColor; // 图片颜色
}

[Serializable]
public class TextConfig : ElementConfig
{
    public string text; // 文本内容
    public string textColor; // 文本颜色
    public int fontSize; // 字体大小
    public string alignment; // 文本对齐方式
    public string font; // 字体资源路径
}

[Serializable]
public class ButtonTextConfig
{
    public string content; // 文本内容
    public string textColor; // 文本颜色
    public int fontSize; // 字体大小
    public string alignment; // 文本对齐方式
    public string font; // 字体资源路径
}

[Serializable]
public class DeviceConfig
{
    public string targetIp; // 目标设备 IP
    public int port; // 目标设备端口
    public string command; // 命令
    public string commandType; // 命令类型：HTTP_GET、TCP、UDP等
    public string payload; // 命令数据
    public bool isHex; // 是否以 16 进制格式发送数据
}

[Serializable]
public class Position
{
    public float x; // X 坐标
    public float y; // Y 坐标
}

[Serializable]
public class Size
{
    public float width; // 宽度
    public float height; // 高度
}

[Serializable]
public class VideoConfig : ElementConfig
{
    public string videoURL; // 视频资源路径
    public bool autoPlay;   // 是否自动播放
    public bool loop;       // 是否循环播放
    public bool isMute;     //是否静音
    public VideoControlsConfig controls; // 视频控制配置
}

[Serializable]
public class VideoControlsConfig
{
    public VideoButtonConfig playPauseButton; // 播放/暂停按钮
}

[Serializable]
public class VideoButtonConfig
{
    public Position position; // 按钮位置
    public Size size;         // 按钮尺寸
    public string playImageURL; // 播放状态的图标
    public string pauseImageURL; // 暂停状态的图标
    public ButtonTextConfig text; // 按钮文本配置
}

[Serializable]
public class ChatPanelConfig
{
    public Position position; // 聊天面板位置
    public Size size; // 聊天面板尺寸
    public ImageConfig chatPanelBackgroundID;
    // 聊天输入框
    public ImageConfig inputFieldBackgroundID; // 输入框背景图片ID
    public ImageConfig sendButtonImageID; // 发送按钮图片ID

    // 案例标题
    public ImageConfig casePTitleImageID; // 案例标题图片ID

    public ImageConfig casePButton1ImageID; // 案例按钮1图片ID
    public ImageConfig casePButton2ImageID; // 案例按钮2图片ID
    public ImageConfig casePButton3ImageID; // 案例按钮3图片ID
    public ImageConfig casePButton4ImageID; // 案例按钮4图片ID

    // 控制按钮
    public ImageConfig interruptButtonImageID; // 打断按钮图片ID

    public ImageConfig muteButtonImageID; // 静音按钮图片ID
    public ImageConfig unmuteButtonImageID; // 非静音按钮图片ID

    public ImageConfig countdownButtonImageID; // 倒计时按钮图片ID

}

[Serializable]
public class DigitalHumanConfig
{
    public string name; // 角色名称
    public Position position; // 位置信息
    public Size size; // 控件尺寸
    public string modelID; // 数字人模型ID（与视频数字人模型）
    public string role_id; // 角色ID
    public string llm_id; // 指定大模型AgentID
    public string rag_id; // 指定知识库ID
    public string speakerId; // 指定声音ID
    public string projectId; // 项目 ID
    public string engineeringId; // 项目 ID
    public ChatPanelConfig chatPanel; // 聊天面板配置
}