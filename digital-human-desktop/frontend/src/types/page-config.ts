// 基于 PageConfig.cs 的 TypeScript 类型定义

export interface Position {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

// 背景配置
export interface BackgroundConfig {
  imageURL: string;
}

// 基础元素配置
export interface ElementConfig {
  type: 'button' | 'image' | 'text' | 'video' | 'chatpanelimage';
  name: string;
  position: Position;
  size: Size;
}

// 按钮文本配置
export interface ButtonTextConfig {
  content: string;
  textColor: string;
  fontSize: number;
  alignment: string;
  font: string;
}

// 设备配置
export interface DeviceConfig {
  targetIp: string;
  port: number;
  command: string;
  commandType: 'HTTP_GET' | 'TCP' | 'UDP';
  payload: string;
  isHex: boolean;
}

// 按钮配置
export interface ButtonConfig extends ElementConfig {
  type: 'button';
  color: string;
  spriteURL: string;
  pressedSpriteURL: string;
  actionType: string;
  devices: DeviceConfig[];
  targetPageId: string;
  text: ButtonTextConfig;
  cooldownSeconds: number;
}

// 图片配置
export interface ImageConfig extends ElementConfig {
  type: 'image';
  imageURL: string;
  imageColor: string;
}

// 文本配置
export interface TextConfig extends ElementConfig {
  type: 'text';
  text: string;
  textColor: string;
  fontSize: number;
  alignment: string;
  font: string;
}

// 视频按钮配置
export interface VideoButtonConfig {
  position: Position;
  size: Size;
  playImageURL: string;
  pauseImageURL: string;
  text: ButtonTextConfig;
}

// 视频控制配置
export interface VideoControlsConfig {
  playPauseButton: VideoButtonConfig;
}

// 视频配置
export interface VideoConfig extends ElementConfig {
  type: 'video';
  videoURL: string;
  autoPlay: boolean;
  loop: boolean;
  isMute: boolean;
  controls: VideoControlsConfig;
}

// 聊天面板配置
export interface ChatPanelConfig {
  chatPanelBackgroundID: ImageConfig;
  inputFieldBackgroundID: ImageConfig;
  sendButtonImageID: ImageConfig;
  casePTitleImageID: ImageConfig;
  casePButton1ImageID: ImageConfig;
  casePButton2ImageID: ImageConfig;
  casePButton3ImageID: ImageConfig;
  casePButton4ImageID: ImageConfig;
  interruptButtonImageID: ImageConfig;
  muteButtonImageID: ImageConfig;
  unmuteButtonImageID: ImageConfig;
  countdownButtonImageID: ImageConfig;
}

// 数字人配置
export interface DigitalHumanConfig {
  name: string;
  position: Position;
  size: Size;
  modelID: string;
  role_id: string;
  llm_id: string;
  rag_id: string;
  speakerId: string;
  projectId: string;
  engineeringId: string;
  chatPanel: ChatPanelConfig;
}

// 页面配置
export interface Page {
  name: string;
  digitalHuman: DigitalHumanConfig;
  background: BackgroundConfig;
  elements: (ButtonConfig | ImageConfig | TextConfig | VideoConfig)[];
}

// 根页面配置
export interface PageConfig {
  setIP: string;
  projectId: string;
  userId: string;
  mainpage: number;
  screenwidth: string;
  screenheight: string;
  digitalHuman: DigitalHumanConfig;
  data: Page[];
}

// Tauri API 相关类型
export interface TauriAPI {
  savePageConfig: (projectId: string, config: PageConfig) => Promise<string>;
  loadPageConfig: (projectId: string) => Promise<PageConfig>;
  getAllProjects: () => Promise<ProjectInfo[]>;
  executePythonScript: (script: string, args?: Record<string, any>) => Promise<string>;
  loadUnityBuild: (buildName: string) => Promise<string>;
  sendMessageToUnity: (gameObject: string, method: string, parameter: any) => Promise<string>;
  getAssetPath: (filename: string) => Promise<string>;
  getEmbeddedHtmlPath: (filename: string) => Promise<string>;
}

export interface ProjectInfo {
  id: string;
  name: string;
  description: string;
  created_at: string;
  updated_at: string;
}
