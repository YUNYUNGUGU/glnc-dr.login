pub const SHORTCUT_DESCRIPTION: &str = "桂林师范学院校园网自动登录（后台）";
pub const MENU_SHORTCUT_DESCRIPTION: &str = "桂林师范学院校园网自动登录";
pub const UNINSTALL_SHORTCUT_DESCRIPTION: &str = "卸载桂林师院校园网自动登录";

pub const TRAY_AUTH_NOW: &str = "立即认证一次";
pub const TRAY_TOGGLE_ON: &str = "开启自动登录";
pub const TRAY_TOGGLE_OFF: &str = "关闭自动登录";
pub const TRAY_OPEN_MENU: &str = "打开主菜单";
pub const TRAY_OPEN_LOG: &str = "查看运行日志";
pub const TRAY_EXIT: &str = "退出后台服务";
pub const TRAY_LOG_MISSING: &str = "运行日志尚未生成。";
pub const TRAY_UI_RUNNING: &str = "主菜单已在运行。";
pub const TRAY_STATUS_ENABLED: &str = "自动登录：已开启";
pub const TRAY_STATUS_DISABLED: &str = "自动登录：已关闭";
pub const TRAY_STATUS_STOPPED: &str = "后台探测已停止";
pub const TRAY_NETWORK_OK: &str = "网络：正常";
pub const TRAY_NETWORK_DOWN: &str = "网络：已断开";
pub const TRAY_NETWORK_UNKNOWN: &str = "网络：未探测";
pub const TRAY_NO_AUTH_YET: &str = "尚未执行认证";

pub const LOGOUT_NEEDS_ACCOUNT: &str = "尚未配置账号密码，无法注销。";
pub const LOGOUT_NIC_FAILED: &str = "未能确定可访问认证服务器的网卡，无法注销。";
pub const LOGOUT_DONE: &str = "已注销校园网登录。";

pub const NOTIFY_AUTH_TITLE: &str = "校园网认证";
pub const NOTIFY_AUTH_OK_TEXT: &str = "重新认证成功，网络已恢复。";

pub const AUTO_START_ON_DONE: &str = "已开启开机自启动。";
pub const AUTO_START_REMOVE_FAILED: &str =
    "启动快捷方式删除失败，请以管理员身份重新运行本程序后重试。";

pub const UNINSTALL_NOTE: &str = "桂林师院校园网自动登录 卸载说明\r\n\r\n1. 打开本程序，在主界面点击“卸载此程序”即可完成卸载；也可使用开始菜单中的\r\n   “卸载 桂林师院校园网自动登录”，或在系统“应用和功能”中选择本程序后卸载。\r\n2. 卸载会删除程序目录、开机自启快捷方式、开始菜单与桌面快捷方式、\r\n   注册表卸载信息与账号配置。\r\n3. 若程序已被删除，可手动删除以下内容：\r\n   目录：C:\\Program Files\\GuishiCampusNet（旧版本遗留目录：C:\\GuishiCampusNet）\r\n   快捷方式：当前用户\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\桂林师院校园网助手.lnk\r\n   快捷方式：C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\桂林师院校园网自动登录\\\r\n   快捷方式：C:\\Users\\Public\\Desktop\\桂林师院校园网自动登录.lnk\r\n   注册表：HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\GuishiNetLogin\r\n";
