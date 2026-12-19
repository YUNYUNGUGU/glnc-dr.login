// 桂林师范学院校园网自动登录工具

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Globalization;
using System.IO;
using System.Net;
using System.Net.NetworkInformation;
using System.Net.Sockets;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using Microsoft.Win32;

[assembly: AssemblyTitle("桂林师院校园网自动登录")]
[assembly: AssemblyProduct("桂林师院校园网自动登录")]
[assembly: AssemblyCompany("")]
[assembly: AssemblyDescription("桂林师范学院校园网自动登录工具")]
[assembly: AssemblyFileVersion("1.1.0.0")]
[assembly: AssemblyVersion("1.1.0.0")]

namespace GuishiNet
{
    /// <summary>
    /// 全局常量定义
    /// </summary>
    internal static class Constants
    {
        public const string DisplayName = "桂林师院校园网自动登录";
        public const string AppVersion = "1.1.0";

        public const string ExeName = "GuishiNetLogin.exe";
        public const string MarkerFile = "install.marker";
        public const string ConfigFile = "config.json";
        public const string StateFile = "state.json";
        public const string LogFile = "log.txt";
        public const string NoteFile = "卸载说明.txt";
        public const string ShortcutFile = "桂林师院校园网助手.lnk";
        public const string StartMenuFolder = "桂林师院校园网自动登录";
        public const string StartMenuShortcutFile = "桂林师院校园网自动登录.lnk";
        public const string UninstallShortcutFile = "卸载 桂林师院校园网自动登录.lnk";
        public const string DesktopShortcutFile = "桂林师院校园网自动登录.lnk";
        public const string Publisher = "桂林师范学院校园网助手";

        public const string LegacyStartMenuFolder = "桂林师院校园网自动认证";
        public const string LegacyStartMenuShortcutFile = "桂林师院校园网自动认证.lnk";
        public const string LegacyUninstallShortcutFile = "卸载 桂林师院校园网自动认证.lnk";
        public const string LegacyDesktopShortcutFile = "桂林师院校园网自动认证.lnk";

        public const string ArgBoot = "-boot";
        public const string ArgInstalled = "-installed";
        public const string ArgInstallElevated = "-install-elevated";
        public const string ArgUninstallElevated = "-uninstall-elevated";
        public const string ArgRepairElevated = "-repair-elevated";
        public const string ArgUpdateElevated = "-update-elevated";
        public const string ArgUninstall = "-uninstall";
        public const string ArgUninstallQuiet = "-uninstall-quiet";

#if TESTBUILD
        // 测试构建独立命名
        public const string MutexDaemon = @"Local\GuishiNet_Daemon_Test";
        public const string MutexUi = @"Local\GuishiNet_UI_Test";
        public const string EventReadyPrefix = @"Local\GuishiReadyTest_";
        public const string EventWakeDaemon = @"Local\GuishiNet_Wake_Test";
#else
        public const string MutexDaemon = @"Local\GuishiNet_Daemon";
        public const string MutexUi = @"Local\GuishiNet_UI";
        public const string EventReadyPrefix = @"Local\GuishiReady_";
        public const string EventWakeDaemon = @"Local\GuishiNet_Wake";
#endif

        public const int LogMaxLines = 300;
        public const int LogKeepLines = 260;
        public const int LogMaxLinesMin = 50;
        public const int LogMaxLinesMax = 2000;
        public const int LogKeepMarginLines = 40;
        public const int CopyVerifyTimeoutMs = 30000;
        public const int CopyVerifyIntervalMs = 1000;
        public const int ChildReadyTimeoutMs = 15000;
        public const int DaemonIdlePollMs = 5000;
        public const int HttpTimeoutMs = 10000;
        public const int MutexWaitMs = 3000;
        public const int ProcessKillWaitMs = 3000;
        public const int DirectoryRemoveWaitMs = 15000;

        public const int ProbeIntervalMin = 3;
        public const int ProbeIntervalMax = 3600;
        public const int RetryCountMin = 1;
        public const int RetryCountMax = 10;
        public const int TimeoutMinMs = 500;
        public const int TimeoutMaxMs = 10000;
        public const int RetryIntervalMin = 10;
        public const int RetryIntervalMax = 3600;

        public const int NotifyTextLimit = 180;
        public const int NotifyVisibleMs = 8000;
    }

    /// <summary>
    /// 用户可见文案
    /// </summary>
    internal static class Text
    {
        public const string Banner =
            "============================================================\r\n" +
            "  桂林师院校园网自动登录\r\n" +
            "============================================================";

        public const string Intro =
            "  应用介绍\r\n" +
            "  本程序在后台自动检查校园网登录健康状态";

        public const string InstallPrompt = "按下回车继续，程序将会安装到你的电脑上。（按 Q 退出安装）";
        public const string AntivirusHint =
            "请在 Windows 安全中心或第三方杀毒软件中，将 C:\\GuishiCampusNet 加入信任后重新运行本程序。";
        public const string ShortcutDescription = "桂林师范学院校园网自动登录（后台）";
        public const string MenuShortcutDescription = "桂林师范学院校园网自动登录";
        public const string UninstallShortcutDescription = "卸载桂林师院校园网自动登录";

        public const string TrayAuthNow = "立即认证一次";
        public const string TrayToggleOn = "开启自动登录";
        public const string TrayToggleOff = "关闭自动登录";
        public const string TrayOpenMenu = "打开主菜单";
        public const string TrayOpenLog = "查看运行日志";
        public const string TrayExit = "退出后台守护";
        public const string TrayLogMissing = "运行日志尚未生成。";
        public const string TrayUiRunning = "主菜单已在运行。";
        public const string TrayStatusEnabled = "自动登录：已开启";
        public const string TrayStatusDisabled = "自动登录：已关闭";
        public const string TrayStatusStopped = "后台探测已停止";
        public const string TrayNetworkOk = "网络：正常";
        public const string TrayNetworkDown = "网络：已断开";
        public const string TrayNetworkUnknown = "网络：未探测";
        public const string TrayNoAuthYet = "尚未执行认证";
        public const string ConfigMissing = "请先配置登录账号密码";
        public const string AccountPrompt = "请输入校园网账号：";
        public const string PasswordPrompt = "请输入校园网密码：";

        public const string AccountSetupTitle = "================= 配置登录账号 =================";
        public const string AccountStepIsp = "  按数字选择运营商";
        public const string AccountStepConfirm = "  核对账号、密码与运营商";
        public const string AccountRetry = "按任意键重新输入...";
        public const string ConfirmPrompt = "请确认账号、密码与运营商，无误请按回车继续（按 N 重新输入）：";

        public const string IspOptionFormat = "  [{0}] {1}";
        public const string IspCurrentFormat = "  当前选择：{0}";
        public const string IspPrompt = "  请输入数字（回车保持当前选择）> ";
        public const string IspInvalidKey = "  输入无效，请按 0 至 4 之间的数字。";
        public const string AccountConfirmIspFormat = "  运营商：{0}";
        public const string ConfigEditTitle = "================= 编辑配置项 =================";

        public const string LogoutTitle = "================= 注销校园网登录 =================";
        public const string LogoutStepConfirm = "  确认注销？";
        public const string LogoutStepRunning = "  正在注销...";

        public const string UninstallTitle = "================= 卸载程序 =================";
        public const string UninstallStepConfirm = "  确认卸载？";
        public const string UninstallStepRunning = "  正在卸载...";

        public const string LogoutNeedsAccount = "尚未配置账号密码，无法注销。";
        public const string LogoutConfirm = "确定要注销当前校园网登录吗？注销后将无法访问外网。[y/N]：";
        public const string LogoutDaemonWarning = "检测到后台守护正在运行，注销后会被自动重新登录。";
        public const string LogoutDisableAutoPrompt = "是否同时关闭自动登录？[Y/n]：";
        public const string LogoutNicFailed = "未能确定可访问认证服务器的网卡，无法注销。";
        public const string LogoutDone = "[v] 已注销校园网登录。";
        public const string LogoutFailedFormat = "[x] 注销未成功，服务端返回：{0}";

        public const string NotifyAuthTitle = "校园网认证";
        public const string NotifyAuthOkText = "重新认证成功，网络已恢复。";
        public const string NotifyAuthFailFormat = "认证失败：{0}。已进入静默重试，每 {1} 秒重试一次，期间不再提示。";
        public const string AutoStartTitle = "================= 开机自启动设置 =================";
        public const string AutoStartOffDone = "[v] 已关闭开机自启动，下次登录不再自动运行（当前后台进程不受影响）。";
        public const string AutoStartOnDone = "[v] 已开启开机自启动。";
        public const string AutoStartRemoveFailed = "启动快捷方式删除失败，请以管理员身份重新运行本程序后重试。";
        public const string AutoAuthStopped = "已关闭自动登录，后台守护仍在运行以便推送认证结果通知（可在托盘菜单退出）。";
        public const string AutoAuthOnRunning = "  已开启自动登录，后台守护运行中。";
        public const string AutoAuthOnNotReady = "  自动登录已开启，但守护进程尚未就绪，请稍后查看日志。";
        public const string AutoAuthTurningOn = "  正在开启自动登录...";
        public const string AutoAuthTurningOff = "  正在关闭自动登录...";
        public const string AutoAuthOffDone = "  自动登录已关闭。";

        public const string UninstallNote =
            "桂林师院校园网自动登录 卸载说明\r\n" +
            "\r\n" +
            "1. 打开本程序，在主菜单按 0 即可完成卸载；也可使用开始菜单中的\r\n" +
            "   “卸载 桂林师院校园网自动登录”，或在系统“应用和功能”中选择本程序后卸载。\r\n" +
            "2. 卸载会删除程序目录、开机自启快捷方式、开始菜单与桌面快捷方式、\r\n" +
            "   注册表卸载信息与账号配置。\r\n" +
            "3. 若程序已被删除，可手动删除以下内容：\r\n" +
            "   目录：C:\\GuishiCampusNet\r\n" +
            "   快捷方式：当前用户\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\桂林师院校园网助手.lnk\r\n" +
            "   快捷方式：C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\桂林师院校园网自动登录\\\r\n" +
            "   快捷方式：C:\\Users\\Public\\Desktop\\桂林师院校园网自动登录.lnk\r\n" +
            "   注册表：HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\GuishiNetLogin\r\n";

        // 主菜单版面与动态取值词汇
        public const string MenuStatusFormat = "  自动登录：{0}  后台服务： {1}    网络：{2}";
        public const string MenuAccountFormat = "  账号：{0}";
        public const string MenuLastAuthFormat = "  上次认证：{0}（{1}）";
        public const string MenuMacRandomHint1 = "  [提示] 系统已开启“随机硬件地址”（MAC 随机化），可能导致认证掉线或反复重新登录。";
        public const string MenuMacRandomHint2 = "         建议在 设置 → 网络和 Internet → WLAN → 随机硬件地址 中关闭。";
        public const string MenuSectionTitle = "  主菜单";
        public const string MenuItemToggle = "  [1] 开启 / 关闭自动登录";
        public const string MenuItemAccount = "  [2] 更改账号信息";
        public const string MenuItemConfig = "  [3] 编辑参数配置";
        public const string MenuItemDiagnose = "  [4] 诊断测试";
        public const string MenuItemLogout = "  [5] 注销校园网登录";
        public const string MenuItemAutoStart = "  [6] 开机自启动控制";
        public const string MenuItemUninstall = "  [0] 卸载此程序";

        public const string WordEnabled = "已开启";
        public const string WordDisabled = "已关闭";
        public const string WordDaemonRunning = "守护中";
        public const string WordDaemonRestart = "未运行（按 1 重新启动）";
        public const string WordDaemonStopped = "未运行";
        public const string WordNetworkOk = "正常";
        public const string WordNetworkDown = "已断开";
        public const string WordNotConfigured = "未配置";

        // 安装与重装流程
        public const string InstallLaunching = "[v] 正在启动程序，本窗口即将关闭...";
        public const string InstallLaunchFailed = "[x] 启动程序失败，可能被 UAC 拒绝或杀毒软件拦截。";
        public const string ReinstallPrompt = "是否重新安装？（重新安装将会先卸载现有版本）[y/N]：";
        public const string LaunchingInstalled = "正在启动程序...";

        // 就地更新流程
        public const string InstalledDetectedFormat = "检测到本机已安装：{0}（版本 {1}）";
        public const string UpdateAvailableFormat = "当前版本 {0} 比已安装的 {1} 更新。";
        public const string UpdateContentsNote = "  本次更新修复了句柄未释放问题，避免内存与句柄持续增长。";
        public const string UpdateConfirmPrompt = "是否立即更新？[Y/n]：";
        public const string UpdateCancelled = "已取消更新。";
        public const string UpdateStarting = "正在更新...";
        public const string UpdateElevateFailed = "无法启动更新程序（可能取消了管理员授权），更新未执行。";
        public const string UpdateFailedFormat = "更新失败，退出码 {0}。";
        public const string UpdateDoneFormat = "[v] 已更新到版本 {0}，正在启动新版本...";
        public const string UpdateDaemonRestored = "  后台守护已重新启动，自动登录继续运行。";
        public const string UpdateDaemonRestartFailed = "  后台守护启动失败，请在新版本主菜单按 1 重新开启。";
        public const string UninstallScopeFormat = "  将删除 {0}和所有配置文件。";
        public const string UninstallConfirmFormat = "确定要卸载本程序吗？将删除 {0}和所有配置文件。";
        public const string UninstallElevatedDone = "[v] 已删除配置文件";

        // 编辑参数配置页
        public const string ConfigMenuTitle = "  编辑配置（输入 0 返回）";
        public const string ConfigItemInterval = "  [1] 健康探测间隔（秒）        ：{0}";
        public const string ConfigItemRetryCount = "  [2] 认证尝试次数          ：{0}";
        public const string ConfigItemTimeout = "  [3] 健康探测超时（毫秒）      ：{0}";
        public const string ConfigItemHost = "  [4] 健康探测地址（域名/IPv4） ：{0}";
        public const string ConfigItemRetryInterval = "  [5] 失败重试间隔（秒）    ：{0}";
        public const string ConfigItemLog = "  [6] 日志记录              ：{0}";
        public const string ConfigItemLogMax = "  [7] 日志最大记录数量      ：{0}";
        public const string ConfigItemBack = "  [0] 返回主菜单";
        public const string ConfigMissingFile = "  配置文件不存在，请先完成账号配置。";
        public const string ConfigSaving = "  正在保存配置...";
        public const string ConfigSaved = "  配置已保存。";

        // 配置项名称
        public const string NameProbeInterval = "健康探测间隔（秒）";
        public const string NameRetryCount = "认证尝试次数（一轮内）";
        public const string NameProbeTimeout = "健康探测超时（毫秒）";
        public const string NameProbeHost = "健康探测地址（域名或 IPv4）";
        public const string NameRetryInterval = "失败重试间隔（秒）";
        public const string NameLog = "日志记录";
        public const string NameLogMaxLines = "日志最大记录数量";

        // 日志级别选择页与词汇
        public const string LogPromptFormat = "  项目：日志记录    当前值：{0}";
        public const string LogOptionOff = "  [1] 关闭";
        public const string LogOptionProblem = "  [2] 错误（默认，只记录失败与异常）";
        public const string LogOptionAll = "  [3] 调试（每次执行都记录）";
        public const string WordLogOff = "off";
        public const string WordLogProblem = "错误";
        public const string WordLogAll = "调试";
    }

    /// <summary>
    /// 路径解析
    /// </summary>
    internal static class Paths
    {
#if TESTBUILD
        public static readonly string InstallDir = Path.Combine(Path.GetTempPath(), "GuishiTest");
        public static readonly string StartupDir = Path.Combine(Path.GetTempPath(), "GuishiTestStartup");
        public static readonly string StartMenuDir = Path.Combine(Path.GetTempPath(), "GuishiTestStartMenu", Constants.StartMenuFolder);
        public static readonly string DesktopDir = Path.Combine(Path.GetTempPath(), "GuishiTestDesktop");
#else
        public const string InstallDir = @"C:\GuishiCampusNet";
        public static string StartupDir { get { return ResolveStartupDir(); } }
        public static string StartMenuDir { get { return ResolveCommonFolder(Environment.SpecialFolder.CommonPrograms, Constants.StartMenuFolder); } }
        public static string DesktopDir { get { return ResolveCommonFolder(Environment.SpecialFolder.CommonDesktopDirectory, null); } }
#endif

        public static string InstalledExe { get { return Path.Combine(InstallDir, Constants.ExeName); } }
        public static string MarkerPath { get { return Path.Combine(InstallDir, Constants.MarkerFile); } }
        public static string ConfigPath { get { return Path.Combine(InstallDir, Constants.ConfigFile); } }
        public static string StatePath { get { return Path.Combine(InstallDir, Constants.StateFile); } }
        public static string LogPath { get { return Path.Combine(InstallDir, Constants.LogFile); } }
        public static string NotePath { get { return Path.Combine(InstallDir, Constants.NoteFile); } }
        public static string ShortcutPath { get { return Path.Combine(StartupDir, Constants.ShortcutFile); } }
        public static string StartMenuShortcutPath { get { return Path.Combine(StartMenuDir, Constants.StartMenuShortcutFile); } }
        public static string UninstallShortcutPath { get { return Path.Combine(StartMenuDir, Constants.UninstallShortcutFile); } }
        public static string DesktopShortcutPath { get { return Path.Combine(DesktopDir, Constants.DesktopShortcutFile); } }

        /// <summary>
        /// 改名前的开始菜单程序组与快捷方式路径，供卸载与回滚阶段清理旧名称残留
        /// </summary>
        public static string LegacyStartMenuDir { get { return Path.Combine(Path.GetDirectoryName(StartMenuDir), Constants.LegacyStartMenuFolder); } }
        public static string LegacyStartMenuShortcutPath { get { return Path.Combine(LegacyStartMenuDir, Constants.LegacyStartMenuShortcutFile); } }
        public static string LegacyUninstallShortcutPath { get { return Path.Combine(LegacyStartMenuDir, Constants.LegacyUninstallShortcutFile); } }
        public static string LegacyDesktopShortcutPath { get { return Path.Combine(DesktopDir, Constants.LegacyDesktopShortcutFile); } }

        public static string SelfExe
        {
            get
            {
                try
                {
                    using (Process self = Process.GetCurrentProcess())
                    {
                        return self.MainModule.FileName;
                    }
                }
                catch
                {
                    try { return Assembly.GetExecutingAssembly().Location; }
                    catch { return Environment.GetCommandLineArgs()[0]; }
                }
            }
        }

        /// <summary>
        /// 判断两个路径是否指向同一位置，忽略大小写与结尾分隔符
        /// </summary>
        public static bool SamePath(string left, string right)
        {
            if (string.IsNullOrEmpty(left) || string.IsNullOrEmpty(right)) return false;
            try
            {
                string a = Path.GetFullPath(left).TrimEnd('\\');
                string b = Path.GetFullPath(right).TrimEnd('\\');
                return string.Equals(a, b, StringComparison.OrdinalIgnoreCase);
            }
            catch { return false; }
        }

        public static bool IsUnder(string path, string directory)
        {
            if (string.IsNullOrEmpty(path) || string.IsNullOrEmpty(directory)) return false;
            try
            {
                string normalizedDirectory = Path.GetFullPath(directory).TrimEnd('\\') + "\\";
                string normalizedPath = Path.GetFullPath(path);
                return normalizedPath.StartsWith(normalizedDirectory, StringComparison.OrdinalIgnoreCase);
            }
            catch { return false; }
        }

#if !TESTBUILD
        private const int WtsUserName = 5;

        /// <summary>
        /// 解析本机所有用户共享的目录
        /// </summary>
        private static string ResolveCommonFolder(Environment.SpecialFolder folder, string leaf)
        {
            string directory;
            try { directory = Environment.GetFolderPath(folder); }
            catch { directory = ""; }

            if (string.IsNullOrEmpty(directory))
            {
                // 共享目录不可用时回退到当前用户目录
                Environment.SpecialFolder fallback = folder == Environment.SpecialFolder.CommonPrograms
                    ? Environment.SpecialFolder.Programs
                    : Environment.SpecialFolder.DesktopDirectory;
                try { directory = Environment.GetFolderPath(fallback); }
                catch { directory = ""; }
            }
            if (string.IsNullOrEmpty(directory)) directory = Path.GetTempPath();
            if (!string.IsNullOrEmpty(leaf)) directory = Path.Combine(directory, leaf);

            try
            {
                if (!Directory.Exists(directory)) Directory.CreateDirectory(directory);
            }
            catch { }
            return directory;
        }

        [DllImport("kernel32.dll")]
        private static extern uint WTSGetActiveConsoleSessionId();

        [DllImport("wtsapi32.dll", CharSet = CharSet.Unicode)]
        private static extern bool WTSQuerySessionInformationW(IntPtr server, uint sessionId, int infoClass, out IntPtr buffer, out int bytesReturned);

        [DllImport("wtsapi32.dll")]
        private static extern void WTSFreeMemory(IntPtr buffer);

        /// <summary>
        /// 解析启动目录
        /// </summary>
        private static string ResolveStartupDir()
        {
            string profile = ResolveConsoleUserProfile();
            string relative = @"AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup";
            string directory = string.IsNullOrEmpty(profile)
                ? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Microsoft\Windows\Start Menu\Programs\Startup")
                : Path.Combine(profile, relative);
            try
            {
                if (!Directory.Exists(directory)) Directory.CreateDirectory(directory);
            }
            catch { }
            return directory;
        }

        /// <summary>
        /// 得到用户目录
        /// </summary>
        private static string ResolveConsoleUserProfile()
        {
            string userName = null;
            uint sessionId = WTSGetActiveConsoleSessionId();
            if (sessionId != 0xFFFFFFFF)
            {
                IntPtr buffer;
                int bytes;
                if (WTSQuerySessionInformationW(IntPtr.Zero, sessionId, WtsUserName, out buffer, out bytes))
                {
                    try { userName = Marshal.PtrToStringUni(buffer); }
                    finally { WTSFreeMemory(buffer); }
                }
            }
            if (string.IsNullOrEmpty(userName)) return null;

            try
            {
                using (RegistryKey key = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList"))
                {
                    if (key == null) return null;
                    foreach (string subKeyName in key.GetSubKeyNames())
                    {
                        using (RegistryKey subKey = key.OpenSubKey(subKeyName))
                        {
                            if (subKey == null) continue;
                            string profilePath = subKey.GetValue("ProfileImagePath") as string;
                            if (string.IsNullOrEmpty(profilePath)) continue;
                            string leaf = Path.GetFileName(profilePath.TrimEnd('\\'));
                            if (string.Equals(leaf, userName, StringComparison.OrdinalIgnoreCase) && Directory.Exists(profilePath))
                            {
                                return profilePath;
                            }
                        }
                    }
                }
            }
            catch { }
            return null;
        }
#endif
    }

    /// <summary>
    /// 日志级别
    /// </summary>
    internal enum LogLevel
    {
        Off = 0,
        Problem = 1,
        All = 2
    }

    /// <summary>
    /// 运行日志
    /// </summary>
    internal static class Logger
    {
        public const string FileHeader = "# 桂林师院校园网自动登录 运行日志";

        private static readonly object SyncRoot = new object();
        private static readonly UTF8Encoding LogEncoding = new UTF8Encoding(true);
        private static LogLevel _level = LogLevel.Problem;
        private static int _maxLines = Constants.LogMaxLines;
        private static int _lineCount = -1;
        private static long _fileLength = -1;

        /// <summary>
        /// 返回已知的日志行数
        /// </summary>
        private static int CountLines()
        {
            if (_lineCount < 0) return -1;
            try
            {
                if (!File.Exists(Paths.LogPath)) return 0;
                if (new FileInfo(Paths.LogPath).Length != _fileLength) return -1;
            }
            catch { return -1; }
            return _lineCount;
        }

        /// <summary>
        /// 记录本次写入后的文件字节数，供下次追加前做廉价校验
        /// </summary>
        private static void RememberSize()
        {
            try { _fileLength = new FileInfo(Paths.LogPath).Length; }
            catch { _fileLength = -1; }
        }

        /// <summary>
        /// 按配置初始化日志级别与滚动上限
        /// </summary>
        public static void Configure(bool enabled, string levelText, int maxLines)
        {
            if (maxLines >= Constants.LogMaxLinesMin && maxLines <= Constants.LogMaxLinesMax)
            {
                _maxLines = maxLines;
            }
            Configure(enabled, levelText);
        }

        public static void Configure(bool enabled, string levelText)
        {
            if (!enabled)
            {
                _level = LogLevel.Off;
                return;
            }
            _level = ParseLevel(levelText);
        }

        /// <summary>
        /// 将日志级别文本转换为枚举，未知值按仅问题处理。
        /// </summary>
        public static LogLevel ParseLevel(string levelText)
        {
            if (string.IsNullOrEmpty(levelText)) return LogLevel.Problem;
            string value = levelText.Trim().ToLowerInvariant();
            if (value == "off") return LogLevel.Off;
            if (value == "all") return LogLevel.All;
            return LogLevel.Problem;
        }

        public static string LevelText(LogLevel level)
        {
            if (level == LogLevel.Off) return "off";
            if (level == LogLevel.All) return "all";
            return "problem";
        }

        public static void Info(string message)
        {
            Write("INFO", message);
        }

        public static void Warn(string message)
        {
            Write("WARN", message);
        }

        public static void Error(string message)
        {
            Write("ERROR", message);
        }

        /// <summary>
        /// 写入一行日志。级别为关闭时不写入；级别为仅问题时不写入 INFO 行。
        /// </summary>
        private static void Write(string tag, string message)
        {
            if (_level == LogLevel.Off) return;
            if (_level == LogLevel.Problem && tag != "WARN" && tag != "ERROR") return;

            lock (SyncRoot)
            {
                try
                {
                    string directory = Path.GetDirectoryName(Paths.LogPath);
                    if (!string.IsNullOrEmpty(directory) && !Directory.Exists(directory)) Directory.CreateDirectory(directory);

                    string line = string.Format(
                        CultureInfo.InvariantCulture,
                        "{0} [{1}] {2}",
                        DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture),
                        tag,
                        message);

                    List<string> lines = new List<string>();
                    int knownCount = CountLines();

                    // 未达到上限时直接追加
                    if (knownCount >= 0 && knownCount < _maxLines)
                    {
                        if (knownCount == 0)
                        {
                            File.AppendAllText(Paths.LogPath, FileHeader + Environment.NewLine + line + Environment.NewLine, LogEncoding);
                            _lineCount = 2;
                        }
                        else
                        {
                            File.AppendAllText(Paths.LogPath, line + Environment.NewLine, LogEncoding);
                            _lineCount = knownCount + 1;
                        }
                        RememberSize();
                        return;
                    }

                    if (File.Exists(Paths.LogPath))
                    {
                        lines.AddRange(File.ReadAllLines(Paths.LogPath, Encoding.UTF8));
                    }
                    if (lines.Count == 0)
                    {
                        lines.Add(FileHeader);
                    }
                    lines.Add(line);

                    if (lines.Count > _maxLines)
                    {
                        int removeCount = lines.Count - (_maxLines - Constants.LogKeepMarginLines);
                        lines.RemoveRange(1, removeCount);
                    }

                    File.WriteAllLines(Paths.LogPath, lines.ToArray(), LogEncoding);
                    _lineCount = lines.Count;
                    RememberSize();
                }
                catch
                {

                }
            }
        }
    }

    /// <summary>
    /// 按线程复用 JSON 序列化器
    /// </summary>
    internal static class Json
    {
        [ThreadStatic]
        private static JavaScriptSerializer _serializer;

        public static JavaScriptSerializer Serializer
        {
            get
            {
                if (_serializer == null) _serializer = new JavaScriptSerializer();
                return _serializer;
            }
        }
    }

    /// <summary>
    /// 运行参数配置
    /// </summary>
    internal sealed class Config
    {
        public string Account = "";
        public string Password = "";
        public string ProbeHost = "223.6.6.6";
        public int ProbeIntervalSec = 10;
        public int ProbeTimeoutMs = 3000;
        public string Gateway = "192.168.110.1";
        public int GatewayTimeoutMs = 3000;
        public int RetryCount = 3;
        public int RetryIntervalSec = 60;
        public int AuthRetryDelayMs = 0;
        public int PortalPort = 801;
        public string PortalPath = "/eportal/portal/login";
        public string Callback = "dr1003";
        public int LoginMethod = 1;
        public string WlanAcIp = "192.168.110.2";
        public string WlanAcName = "ME60";
        public string JsVersion = "4.1.3";
        public string PortalV = "4484";
        public string AccountSuffix = "";
        public string LogoutPath = "/eportal/portal/logout";
        public string LogoutCallback = "dr1002";
        public int AcLogout = 0;
        public int RegisterMode = 0;
        public int VlanId = 1;
        public bool Enabled = true;
        public bool LogEnabled = true;
        public string LogLevelText = "problem";
        public int LogMaxLines = Constants.LogMaxLines;

        /// <summary>
        /// 读取配置文件
        /// </summary>
        public static Config Load(string path)
        {
            if (!File.Exists(path)) return null;
            try
            {
                string text = File.ReadAllText(path, Encoding.UTF8);
                JavaScriptSerializer serializer = Json.Serializer;
                Dictionary<string, object> data = serializer.DeserializeObject(text) as Dictionary<string, object>;
                if (data == null) return null;

                Config config = new Config();
                config.Account = GetString(data, "account", config.Account);
                config.Password = GetString(data, "password", config.Password);
                config.ProbeHost = GetString(data, "probe_host", config.ProbeHost);
                config.ProbeIntervalSec = GetInt(data, "probe_interval_sec", config.ProbeIntervalSec);
                config.ProbeTimeoutMs = GetInt(data, "probe_timeout_ms", config.ProbeTimeoutMs);
                config.Gateway = GetString(data, "gateway", config.Gateway);
                config.GatewayTimeoutMs = GetInt(data, "gateway_timeout_ms", config.GatewayTimeoutMs);
                config.RetryCount = GetInt(data, "retry_count", config.RetryCount);
                config.RetryIntervalSec = GetInt(data, "retry_interval_sec", config.RetryIntervalSec);
                config.AuthRetryDelayMs = GetInt(data, "auth_retry_delay_ms", config.AuthRetryDelayMs);
                config.PortalPort = GetInt(data, "portal_port", config.PortalPort);
                config.PortalPath = GetString(data, "portal_path", config.PortalPath);
                config.Callback = GetString(data, "callback", config.Callback);
                config.LoginMethod = GetInt(data, "login_method", config.LoginMethod);
                config.WlanAcIp = GetString(data, "wlan_ac_ip", config.WlanAcIp);
                config.WlanAcName = GetString(data, "wlan_ac_name", config.WlanAcName);
                config.JsVersion = GetString(data, "js_version", config.JsVersion);
                config.PortalV = GetString(data, "portal_v", config.PortalV);
                config.LogoutPath = GetString(data, "logout_path", config.LogoutPath);
                config.LogoutCallback = GetString(data, "logout_callback", config.LogoutCallback);
                config.AcLogout = GetInt(data, "ac_logout", config.AcLogout);
                config.RegisterMode = GetInt(data, "register_mode", config.RegisterMode);
                config.VlanId = GetInt(data, "vlan_id", config.VlanId);
                config.AccountSuffix = GetString(data, "account_suffix", config.AccountSuffix);
                config.Enabled = GetBool(data, "enabled", config.Enabled);
                config.LogEnabled = GetBool(data, "log_enabled", config.LogEnabled);
                config.LogLevelText = GetString(data, "log_level", config.LogLevelText);
                config.LogMaxLines = GetInt(data, "log_max_lines", config.LogMaxLines);
                return config;
            }
            catch
            {
                return null;
            }
        }

        /// <summary>
        /// 保存配置
        /// </summary>
        public void Save(string path)
        {
            string directory = Path.GetDirectoryName(path);
            if (!string.IsNullOrEmpty(directory) && !Directory.Exists(directory)) Directory.CreateDirectory(directory);

            StringBuilder builder = new StringBuilder();
            builder.AppendLine("{");
            AppendString(builder, "account", Account, true);
            AppendString(builder, "password", Password, true);
            AppendString(builder, "probe_host", ProbeHost, true);
            AppendNumber(builder, "probe_interval_sec", ProbeIntervalSec, true);
            AppendNumber(builder, "probe_timeout_ms", ProbeTimeoutMs, true);
            AppendString(builder, "gateway", Gateway, true);
            AppendNumber(builder, "gateway_timeout_ms", GatewayTimeoutMs, true);
            AppendNumber(builder, "retry_count", RetryCount, true);
            AppendNumber(builder, "retry_interval_sec", RetryIntervalSec, true);
            AppendNumber(builder, "auth_retry_delay_ms", AuthRetryDelayMs, true);
            AppendNumber(builder, "portal_port", PortalPort, true);
            AppendString(builder, "portal_path", PortalPath, true);
            AppendString(builder, "callback", Callback, true);
            AppendNumber(builder, "login_method", LoginMethod, true);
            AppendString(builder, "wlan_ac_ip", WlanAcIp, true);
            AppendString(builder, "wlan_ac_name", WlanAcName, true);
            AppendString(builder, "js_version", JsVersion, true);
            AppendString(builder, "portal_v", PortalV, true);
            AppendString(builder, "account_suffix", AccountSuffix, true);
            AppendString(builder, "logout_path", LogoutPath, true);
            AppendString(builder, "logout_callback", LogoutCallback, true);
            AppendNumber(builder, "ac_logout", AcLogout, true);
            AppendNumber(builder, "register_mode", RegisterMode, true);
            AppendNumber(builder, "vlan_id", VlanId, true);
            AppendBool(builder, "enabled", Enabled, true);
            AppendBool(builder, "log_enabled", LogEnabled, true);
            AppendString(builder, "log_level", LogLevelText, true);
            AppendNumber(builder, "log_max_lines", LogMaxLines, false);
            builder.AppendLine("}");

            string tempPath = path + ".tmp";
            File.WriteAllText(tempPath, builder.ToString(), new UTF8Encoding(true));
            if (File.Exists(path)) File.Delete(path);
            File.Move(tempPath, path);
        }

        /// <summary>
        /// 返回配置的浅拷贝
        /// </summary>
        public Config Clone()
        {
            return (Config)MemberwiseClone();
        }

        private static void AppendString(StringBuilder builder, string key, string value, bool trailingComma)
        {
            builder.Append("  \"").Append(key).Append("\": \"").Append(Escape(value)).Append("\"");
            builder.AppendLine(trailingComma ? "," : "");
        }

        private static void AppendNumber(StringBuilder builder, string key, int value, bool trailingComma)
        {
            builder.Append("  \"").Append(key).Append("\": ").Append(value.ToString(CultureInfo.InvariantCulture));
            builder.AppendLine(trailingComma ? "," : "");
        }

        private static void AppendBool(StringBuilder builder, string key, bool value, bool trailingComma)
        {
            builder.Append("  \"").Append(key).Append("\": ").Append(value ? "true" : "false");
            builder.AppendLine(trailingComma ? "," : "");
        }

        private static string Escape(string value)
        {
            if (value == null) return "";
            StringBuilder builder = new StringBuilder(value.Length + 8);
            foreach (char c in value)
            {
                switch (c)
                {
                    case '\\': builder.Append("\\\\"); break;
                    case '"': builder.Append("\\\""); break;
                    case '\r': builder.Append("\\r"); break;
                    case '\n': builder.Append("\\n"); break;
                    case '\t': builder.Append("\\t"); break;
                    default: builder.Append(c); break;
                }
            }
            return builder.ToString();
        }

        private static string GetString(Dictionary<string, object> data, string key, string fallback)
        {
            object value;
            if (!data.TryGetValue(key, out value) || value == null) return fallback;
            return value.ToString();
        }

        private static int GetInt(Dictionary<string, object> data, string key, int fallback)
        {
            object value;
            if (!data.TryGetValue(key, out value) || value == null) return fallback;
            int parsed;
            if (int.TryParse(value.ToString(), NumberStyles.Integer, CultureInfo.InvariantCulture, out parsed)) return parsed;
            return fallback;
        }

        private static bool GetBool(Dictionary<string, object> data, string key, bool fallback)
        {
            object value;
            if (!data.TryGetValue(key, out value) || value == null) return fallback;
            if (value is bool) return (bool)value;
            string text = value.ToString().Trim().ToLowerInvariant();
            if (text == "true" || text == "1") return true;
            if (text == "false" || text == "0") return false;
            return fallback;
        }
    }

    /// <summary>
    /// 运营商后缀映射
    /// </summary>
    internal static class Isp
    {
        public const int Campus = 0;
        public const int Min = 0;
        public const int Max = 4;

        private static readonly string[] Names = new string[] { "校园网", "移动", "电信", "联通", "广电" };
        private static readonly string[] Suffixes = new string[] { "", "@cmcc", "@telecom", "@unicom", "@sarft" };

        /// <summary>
        /// 运营商显示名称
        /// </summary>
        public static string Name(int index)
        {
            if (index < 0 || index >= Names.Length) return Names[Campus];
            return Names[index];
        }

        /// <summary>
        /// 账号后缀，校园网为空字符串
        /// </summary>
        public static string Suffix(int index)
        {
            if (index < 0 || index >= Suffixes.Length) return Suffixes[Campus];
            return Suffixes[index];
        }

        /// <summary>
        /// 由已保存的后缀反查序号
        /// </summary>
        public static int IndexOfSuffix(string suffix)
        {
            if (string.IsNullOrEmpty(suffix)) return Campus;
            string text = suffix.Trim();
            for (int i = 0; i < Suffixes.Length; i++)
            {
                if (string.Equals(Suffixes[i], text, StringComparison.OrdinalIgnoreCase)) return i;
            }
            return Campus;
        }

        public static bool IsValidIndex(int index)
        {
            return index >= Min && index <= Max;
        }
    }

    /// <summary>
    /// 运行状态
    /// </summary>
    internal sealed class RuntimeState
    {
        public bool LastProbeOk;
        public string LastProbeTime = "";
        public string LastProbeDetail = "";
        public string LastAuthTime = "";
        public string LastAuthResult = "";
        public string NicIp = "";
        public string NicMac = "";
        public string DaemonStarted = "";

        /// <summary>
        /// 读取运行状态
        /// </summary>
        public static RuntimeState Load(string path)
        {
            RuntimeState state = new RuntimeState();
            if (!File.Exists(path)) return state;
            try
            {
                string text = File.ReadAllText(path, Encoding.UTF8);
                JavaScriptSerializer serializer = Json.Serializer;
                Dictionary<string, object> data = serializer.DeserializeObject(text) as Dictionary<string, object>;
                if (data == null) return state;
                state.LastProbeOk = ReadBool(data, "last_probe_ok");
                state.LastProbeTime = ReadString(data, "last_probe_time");
                state.LastProbeDetail = ReadString(data, "last_probe_detail");
                state.LastAuthTime = ReadString(data, "last_auth_time");
                state.LastAuthResult = ReadString(data, "last_auth_result");
                state.NicIp = ReadString(data, "nic_ip");
                state.NicMac = ReadString(data, "nic_mac");
                state.DaemonStarted = ReadString(data, "daemon_started");
            }
            catch { }
            return state;
        }

        public void Save(string path)
        {
            try
            {
                StringBuilder builder = new StringBuilder();
                builder.AppendLine("{");
                builder.AppendLine("  \"last_probe_ok\": " + (LastProbeOk ? "true" : "false") + ",");
                builder.AppendLine("  \"last_probe_time\": \"" + Escape(LastProbeTime) + "\",");
                builder.AppendLine("  \"last_probe_detail\": \"" + Escape(LastProbeDetail) + "\",");
                builder.AppendLine("  \"last_auth_time\": \"" + Escape(LastAuthTime) + "\",");
                builder.AppendLine("  \"last_auth_result\": \"" + Escape(LastAuthResult) + "\",");
                builder.AppendLine("  \"nic_ip\": \"" + Escape(NicIp) + "\",");
                builder.AppendLine("  \"nic_mac\": \"" + Escape(NicMac) + "\",");
                builder.AppendLine("  \"daemon_started\": \"" + Escape(DaemonStarted) + "\"");
                builder.AppendLine("}");
                File.WriteAllText(path, builder.ToString(), new UTF8Encoding(true));
            }
            catch { }
        }

        private static string Escape(string value)
        {
            if (string.IsNullOrEmpty(value)) return "";
            return value.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\r", " ").Replace("\n", " ");
        }

        private static string ReadString(Dictionary<string, object> data, string key)
        {
            object value;
            if (!data.TryGetValue(key, out value) || value == null) return "";
            return value.ToString();
        }

        private static bool ReadBool(Dictionary<string, object> data, string key)
        {
            object value;
            if (!data.TryGetValue(key, out value) || value == null) return false;
            if (value is bool) return (bool)value;
            return string.Equals(value.ToString(), "true", StringComparison.OrdinalIgnoreCase);
        }
    }

    /// <summary>
    /// 控制台输入输出封装
    /// </summary>
    internal static class Input
    {
        private const int StdInputHandle = -10;

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr GetStdHandle(int handle);

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern bool GetConsoleMode(IntPtr handle, out uint mode);

        public static bool IsRedirected
        {
            get
            {
                IntPtr handle = GetStdHandle(StdInputHandle);
                uint mode;
                return !GetConsoleMode(handle, out mode);
            }
        }

        /// <summary>
        /// 读取单个按键
        /// </summary>
        public static char ReadKey()
        {
            if (IsRedirected)
            {
                string line = Console.ReadLine();
                if (line == null) return '\0';
                line = line.Trim();
                return line.Length > 0 ? line[0] : '\n';
            }
            ConsoleKeyInfo info = Console.ReadKey(true);
            return info.KeyChar;
        }

        public static string ReadLine(string prompt)
        {
            Console.Write(prompt);
            string line = Console.ReadLine();
            return line == null ? "" : line.Trim();
        }

        /// <summary>
        /// 读取密码
        /// </summary>
        public static string ReadPassword(string prompt)
        {
            Console.Write(prompt);
            if (IsRedirected)
            {
                string redirected = Console.ReadLine();
                return redirected == null ? "" : redirected.Trim();
            }

            StringBuilder builder = new StringBuilder();
            while (true)
            {
                ConsoleKeyInfo info = Console.ReadKey(true);
                if (info.Key == ConsoleKey.Enter)
                {
                    Console.WriteLine();
                    break;
                }
                if (info.Key == ConsoleKey.Backspace)
                {
                    if (builder.Length > 0)
                    {
                        builder.Length--;
                        Console.Write("\b \b");
                    }
                    continue;
                }
                if (!char.IsControl(info.KeyChar))
                {
                    builder.Append(info.KeyChar);
                    Console.Write("*");
                }
            }
            return builder.ToString();
        }

        public static void Pause(string prompt)
        {
            Console.Write(prompt);
            if (IsRedirected) Console.ReadLine();
            else Console.ReadKey(true);
        }
    }

    /// <summary>
    /// 系统调用与进程操作封装
    /// </summary>
    internal static class Shell
    {
        public static bool IsAdmin()
        {
            try
            {
                WindowsIdentity identity = WindowsIdentity.GetCurrent();
                WindowsPrincipal principal = new WindowsPrincipal(identity);
                return principal.IsInRole(WindowsBuiltInRole.Administrator);
            }
            catch { return false; }
        }

        /// <summary>
        /// 运行外部程序并等待结束，输出与退出码通过参数返回。
        /// </summary>
        public static bool Run(string fileName, string arguments, int timeoutMs, out string output, out int exitCode)
        {
            output = "";
            exitCode = -1;
            bool[] timedOut = new bool[1];
            try
            {
                ProcessStartInfo info = new ProcessStartInfo(fileName, arguments);
                info.UseShellExecute = false;
                info.CreateNoWindow = true;
                info.RedirectStandardOutput = true;
                info.RedirectStandardError = true;
                info.StandardOutputEncoding = Encoding.Default;
                info.StandardErrorEncoding = Encoding.Default;
                using (Process process = Process.Start(info))
                {
                    if (process == null) return false;

                    System.Threading.Timer watchdog = null;
                    try
                    {
                        watchdog = new System.Threading.Timer(state =>
                        {
                            timedOut[0] = true;
                            try { if (!process.HasExited) process.Kill(); }
                            catch { }
                        }, null, timeoutMs, Timeout.Infinite);

                        string stdout;
                        string stderr;
                        using (StreamReader outReader = process.StandardOutput)
                        using (StreamReader errReader = process.StandardError)
                        {
                            stdout = outReader.ReadToEnd();
                            stderr = errReader.ReadToEnd();
                        }
                        output = stdout + stderr;

                        if (timedOut[0]) return false;

                        if (!process.WaitForExit(1000))
                        {
                            try { process.Kill(); } catch { }
                            return false;
                        }
                        exitCode = process.ExitCode;
                        return true;
                    }
                    finally
                    {
                        if (watchdog != null) watchdog.Dispose();
                    }
                }
            }
            catch { return false; }
        }

        /// <summary>
        /// 计算文件的 SHA256 摘要，返回大写十六进制字符串。
        /// </summary>
        public static string Sha256(string path)
        {
            using (FileStream stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
            using (SHA256 algorithm = new SHA256Managed())
            {
                byte[] hash = algorithm.ComputeHash(stream);
                StringBuilder builder = new StringBuilder(hash.Length * 2);
                foreach (byte b in hash) builder.Append(b.ToString("X2", CultureInfo.InvariantCulture));
                return builder.ToString();
            }
        }

        public static bool MutexExists(string name)
        {
            try
            {
                using (Mutex mutex = Mutex.OpenExisting(name))
                {
                    return true;
                }
            }
            catch (WaitHandleCannotBeOpenedException) { return false; }
            catch (UnauthorizedAccessException) { return true; }
            catch { return false; }
        }

        public static void KillProcessesInDir(string directory)
        {
            KillProcessesInDir(directory, 0);
        }

        /// <summary>
        /// 结束安装目录下的全部程序实例，返回实际结束的进程数
        /// </summary>
        public static int KillProcessesInDir(string directory, int protectedProcessId)
        {
            int currentId = 0;
            using (Process self = Process.GetCurrentProcess())
            {
                currentId = self.Id;
            }
            int killed = 0;
            string processName = Path.GetFileNameWithoutExtension(Constants.ExeName);
            foreach (Process process in Process.GetProcessesByName(processName))
            {
                try
                {
                    if (process.Id == currentId || process.Id == protectedProcessId) continue;
                    string path = "";
                    try { path = process.MainModule.FileName; } catch { }
                    if (string.IsNullOrEmpty(path) || !Paths.IsUnder(path, directory)) continue;
                    process.Kill();
                    process.WaitForExit(Constants.ProcessKillWaitMs);
                    killed++;
                }
                catch { }
                finally { process.Dispose(); }
            }
            return killed;
        }

        /// <summary>
        /// 以管理员权限重新运行自身并等待结束
        /// </summary>
        public static int RunElevatedSelf(string arguments, int timeoutMs, out bool started)
        {
            started = false;
            try
            {
                ProcessStartInfo info = new ProcessStartInfo(Paths.SelfExe, arguments);
#if TESTBUILD
                info.UseShellExecute = false;
                info.CreateNoWindow = true;
                info.RedirectStandardOutput = true;
                info.RedirectStandardError = true;
#else
                info.UseShellExecute = true;
                info.Verb = "runas";
#endif
                info.WorkingDirectory = Path.GetTempPath();

                using (Process process = Process.Start(info))
                {
                    if (process == null) return -1;
                    started = true;
#if TESTBUILD
                    string childOutput = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd();
                    if (childOutput.Length > 0) Console.Write(childOutput);
#endif
                    if (process.WaitForExit(timeoutMs)) return process.ExitCode;
                    return -2;
                }
            }
            catch
            {
                return -1;
            }
        }

        public static bool StartDaemon()
        {
            try
            {
                ProcessStartInfo info = new ProcessStartInfo(Paths.InstalledExe, Constants.ArgBoot);
                info.UseShellExecute = false;
                info.CreateNoWindow = true;
                info.WorkingDirectory = Paths.InstallDir;
                info.RedirectStandardInput = true;
                info.RedirectStandardOutput = true;
                info.RedirectStandardError = true;
                using (Process process = Process.Start(info)) { }
                return true;
            }
            catch { return false; }
        }

        /// <summary>
        /// 启动一个独立进程
        /// </summary>
        public static bool StartDetached(string fileName, string arguments, bool hidden)
        {
            try
            {
                ProcessStartInfo info = new ProcessStartInfo(fileName, arguments);
                info.WorkingDirectory = Path.GetTempPath();
                if (hidden)
                {
                    info.UseShellExecute = true;
                    info.WindowStyle = ProcessWindowStyle.Hidden;
                }
                else
                {
                    info.UseShellExecute = true;
                }
                using (Process process = Process.Start(info)) { }
                return true;
            }
            catch { return false; }
        }

        /// <summary>
        /// 唤醒后台守护线程，使其立即重新读取配置，无需等待当前探测周期结束
        /// </summary>
        public static bool WakeDaemon()
        {
            try
            {
                using (EventWaitHandle handle = EventWaitHandle.OpenExisting(Constants.EventWakeDaemon))
                {
                    handle.Set();
                    return true;
                }
            }
            catch (WaitHandleCannotBeOpenedException) { return false; }
            catch { return false; }
        }

        /// <summary>
        /// 将目录权限授予本机普通用户组，使非提权进程可写配置与日志
        /// </summary>
        public static void GrantUsersModify(string directory)
        {
#if TESTBUILD
            return;
#else
            string output;
            int exitCode;
            Run("icacls.exe", "\"" + directory + "\" /grant *S-1-5-32-545:(OI)(CI)M", 10000, out output, out exitCode);
#endif
        }
    }

    /// <summary>
    /// 开机自启快捷方式的创建与读取
    /// </summary>
    internal static class Shortcut
    {
        public static bool Create(string path, string target, string arguments, string workingDirectory, string iconPath, string description)
        {
            try
            {
                Type shellType = Type.GetTypeFromProgID("WScript.Shell");
                if (shellType == null) return false;
                object shell = Activator.CreateInstance(shellType);
                object link = shellType.InvokeMember("CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { path });
                if (link == null) return false;
                Type linkType = link.GetType();
                linkType.InvokeMember("TargetPath", BindingFlags.SetProperty, null, link, new object[] { target });
                linkType.InvokeMember("Arguments", BindingFlags.SetProperty, null, link, new object[] { arguments });
                linkType.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, link, new object[] { workingDirectory });
                linkType.InvokeMember("IconLocation", BindingFlags.SetProperty, null, link, new object[] { iconPath + ",0" });
                linkType.InvokeMember("Description", BindingFlags.SetProperty, null, link, new object[] { description });
                linkType.InvokeMember("Save", BindingFlags.InvokeMethod, null, link, null);
                return File.Exists(path);
            }
            catch { return false; }
        }

        public static bool Read(string path, out string target, out string arguments)
        {
            target = "";
            arguments = "";
            if (!File.Exists(path)) return false;
            try
            {
                Type shellType = Type.GetTypeFromProgID("WScript.Shell");
                if (shellType == null) return false;
                object shell = Activator.CreateInstance(shellType);
                object link = shellType.InvokeMember("CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { path });
                if (link == null) return false;
                Type linkType = link.GetType();
                object targetValue = linkType.InvokeMember("TargetPath", BindingFlags.GetProperty, null, link, null);
                object argumentValue = linkType.InvokeMember("Arguments", BindingFlags.GetProperty, null, link, null);
                target = targetValue == null ? "" : targetValue.ToString();
                arguments = argumentValue == null ? "" : argumentValue.ToString();
                return target.Length > 0;
            }
            catch { return false; }
        }

        /// <summary>
        /// 删除快捷方式
        /// </summary>
        public static bool Delete(string path)
        {
            try
            {
                if (File.Exists(path)) File.Delete(path);
                return !File.Exists(path);
            }
            catch { return false; }
        }
    }

    /// <summary>
    /// 安装信息与卸载程序入口的注册表登记
    /// </summary>
    internal static class Registration
    {
        private const string UninstallRoot = @"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\";

#if TESTBUILD
        // 测试构建写入当前用户分支与独立键名
        private const string KeyName = "GuishiNetLoginTest";
        private const string RootDisplay = @"HKEY_CURRENT_USER\";
#else
        private const string KeyName = "GuishiNetLogin";
        private const string RootDisplay = @"HKEY_LOCAL_MACHINE\";
#endif

        public static string KeyFullPath
        {
            get { return RootDisplay + UninstallRoot + KeyName; }
        }

        private static RegistryKey Root
        {
            get
            {
#if TESTBUILD
                return Registry.CurrentUser;
#else
                return Registry.LocalMachine;
#endif
            }
        }

        /// <summary>
        /// 写入安装信息与卸载程序入口
        /// </summary>
        public static bool Write(out string reason)
        {
            reason = "";
            try
            {
                string exe = Paths.InstalledExe;
                long size = 0;
                try { size = new FileInfo(exe).Length; }
                catch { }

                using (RegistryKey key = Root.CreateSubKey(UninstallRoot + KeyName))
                {
                    if (key == null)
                    {
                        reason = "无法创建注册表卸载项";
                        return false;
                    }

                    key.SetValue("DisplayName", Constants.DisplayName, RegistryValueKind.String);
                    key.SetValue("DisplayVersion", Constants.AppVersion, RegistryValueKind.String);
                    key.SetValue("Publisher", Constants.Publisher, RegistryValueKind.String);
                    key.SetValue("DisplayIcon", exe + ",0", RegistryValueKind.String);
                    key.SetValue("InstallLocation", Paths.InstallDir, RegistryValueKind.String);
                    key.SetValue("InstallDate", DateTime.Now.ToString("yyyyMMdd", CultureInfo.InvariantCulture), RegistryValueKind.String);
                    key.SetValue("UninstallString", "\"" + exe + "\" " + Constants.ArgUninstall, RegistryValueKind.String);
                    key.SetValue("QuietUninstallString", "\"" + exe + "\" " + Constants.ArgUninstallQuiet, RegistryValueKind.String);
                    key.SetValue("Comments", Text.MenuShortcutDescription, RegistryValueKind.String);
                    key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                    key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
                    key.SetValue("SystemComponent", 0, RegistryValueKind.DWord);
                    key.SetValue("EstimatedSize", (int)(size / 1024), RegistryValueKind.DWord);
                }

                string uninstallString;
                if (!TryReadUninstallString(out uninstallString))
                {
                    reason = "注册表卸载项写入后校验失败";
                    return false;
                }
                if (uninstallString.IndexOf(exe, StringComparison.OrdinalIgnoreCase) < 0
                    || uninstallString.IndexOf(Constants.ArgUninstall, StringComparison.OrdinalIgnoreCase) < 0)
                {
                    reason = "注册表卸载命令未指向安装目录内的卸载程序";
                    return false;
                }
                return true;
            }
            catch (Exception ex)
            {
                reason = "写入注册表卸载项失败：" + ex.Message;
                return false;
            }
        }

        public static bool Exists()
        {
            try
            {
                using (RegistryKey key = Root.OpenSubKey(UninstallRoot + KeyName))
                {
                    return key != null;
                }
            }
            catch { return false; }
        }

        public static bool TryReadUninstallString(out string uninstallString)
        {
            uninstallString = "";
            try
            {
                using (RegistryKey key = Root.OpenSubKey(UninstallRoot + KeyName))
                {
                    if (key == null) return false;
                    object value = key.GetValue("UninstallString");
                    uninstallString = value == null ? "" : value.ToString();
                    return uninstallString.Length > 0;
                }
            }
            catch { return false; }
        }

        /// <summary>
        /// 删除卸载项
        /// </summary>
        public static bool Remove(out string reason)
        {
            reason = "";
            try
            {
                if (!Exists()) return true;
                Root.DeleteSubKeyTree(UninstallRoot + KeyName, false);
                if (Exists())
                {
                    reason = "注册表卸载项删除失败";
                    return false;
                }
                return true;
            }
            catch (Exception ex)
            {
                reason = "删除注册表卸载项失败：" + ex.Message;
                return false;
            }
        }
    }

    /// <summary>
    /// 安装、卸载与修复流程
    /// </summary>
    internal static class Installer
    {
        /// <summary>
        /// 判断本机是否已安装
        /// </summary>
        public static bool IsInstalled()
        {
            return File.Exists(Paths.MarkerPath) && File.Exists(Paths.InstalledExe);
        }

        public static bool IsInstalledCopy()
        {
            return Paths.SamePath(Paths.SelfExe, Paths.InstalledExe) && IsInstalled();
        }

        /// <summary>
        /// 执行安装。返回 null 表示成功，否则返回失败原因。
        /// </summary>
        public static string Install()
        {
            try
            {
                if (!Directory.Exists(Paths.InstallDir)) Directory.CreateDirectory(Paths.InstallDir);

                string source = Paths.SelfExe;
                string destination = Paths.InstalledExe;
                if (!Paths.SamePath(source, destination))
                {
                    File.Copy(source, destination, true);
                    string reason;
                    if (!VerifyCopy(source, destination, out reason))
                    {
                        Rollback();
                        return reason;
                    }
                }
                else if (!File.Exists(destination))
                {
                    Rollback();
                    return "安装目录内的程序文件缺失";
                }

                string hash = Shell.Sha256(destination);
                long size = new FileInfo(destination).Length;
                File.WriteAllText(Paths.MarkerPath, BuildMarker(source, size, hash), new UTF8Encoding(true));

                if (!File.Exists(Paths.LogPath))
                {
                    File.WriteAllText(Paths.LogPath, Logger.FileHeader + Environment.NewLine, new UTF8Encoding(true));
                }
                File.WriteAllText(Paths.NotePath, Text.UninstallNote, new UTF8Encoding(true));

                Shell.GrantUsersModify(Paths.InstallDir);

                if (!Directory.Exists(Paths.StartupDir)) Directory.CreateDirectory(Paths.StartupDir);

                string shortcutReason;
                if (!CreateStartupShortcut(out shortcutReason))
                {
                    Rollback();
                    return shortcutReason;
                }

                string shellReason;
                if (!CreateShellShortcuts(out shellReason))
                {
                    Rollback();
                    return shellReason;
                }

                string registryReason;
                if (!Registration.Write(out registryReason))
                {
                    Rollback();
                    return registryReason;
                }

                return null;
            }
            catch (Exception ex)
            {
                Rollback();
                return ex.Message;
            }
        }

        /// <summary>
        /// 校验复制结果：文件存在、大小一致、SHA256 一致。
        /// </summary>
        private static bool VerifyCopy(string source, string destination, out string reason)
        {
            reason = "";
            string sourceHash = Shell.Sha256(source);
            long sourceLength = new FileInfo(source).Length;
            DateTime deadline = DateTime.UtcNow.AddMilliseconds(Constants.CopyVerifyTimeoutMs);

            while (DateTime.UtcNow < deadline)
            {
                try
                {
                    if (File.Exists(destination))
                    {
                        FileInfo info = new FileInfo(destination);
                        if (info.Length == sourceLength)
                        {
                            string destinationHash = Shell.Sha256(destination);
                            if (string.Equals(destinationHash, sourceHash, StringComparison.OrdinalIgnoreCase))
                            {
                                return true;
                            }
                        }
                    }
                }
                catch (IOException)
                {

                }
                catch (UnauthorizedAccessException)
                {

                }
                Thread.Sleep(Constants.CopyVerifyIntervalMs);
            }

            reason = "程序文件校验失败，可能被 Windows 安全中心或第三方杀毒软件拦截";
            return false;
        }

        private static string BuildMarker(string source, long size, string hash)
        {
            StringBuilder builder = new StringBuilder();
            builder.AppendLine("app=" + Constants.DisplayName);
            builder.AppendLine("version=" + Constants.AppVersion);
            builder.AppendLine("installed_at=" + DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture));
            builder.AppendLine("source=" + source);
            builder.AppendLine("exe_size=" + size.ToString(CultureInfo.InvariantCulture));
            builder.AppendLine("exe_sha256=" + hash);
            return builder.ToString();
        }

        /// <summary>
        /// 从安装标记中解析已安装版本号
        /// </summary>
        public static string ReadInstalledVersion()
        {
            try
            {
                if (!File.Exists(Paths.MarkerPath)) return null;
                foreach (string line in File.ReadAllLines(Paths.MarkerPath, Encoding.UTF8))
                {
                    if (!line.StartsWith("version=", StringComparison.OrdinalIgnoreCase)) continue;
                    string value = line.Substring("version=".Length).Trim();
                    return value.Length == 0 ? null : value;
                }
            }
            catch { }
            return null;
        }

        /// <summary>
        /// 判断候选版本是否比当前版本更新
        /// </summary>
        public static bool IsNewerVersion(string candidate, string current)
        {
            Version a;
            Version b;
            if (!Version.TryParse(candidate, out a) || !Version.TryParse(current, out b)) return false;
            return a > b;
        }

        /// <summary>
        /// 就地更新
        /// </summary>
        public static string Update()
        {
            try
            {
                if (!IsInstalled()) return "本机未安装，无法更新";

                string source = Paths.SelfExe;
                string destination = Paths.InstalledExe;
                if (Paths.SamePath(source, destination)) return "更新源与目标为同一文件";

                Shell.KillProcessesInDir(Paths.InstallDir, 0);

                try
                {
                    File.Copy(source, destination, true);
                }
                catch (Exception ex)
                {
                    return "复制新程序文件失败：" + ex.Message;
                }

                string reason;
                if (!VerifyCopy(source, destination, out reason)) return reason;

                long size = new FileInfo(destination).Length;
                string hash = Shell.Sha256(destination);
                File.WriteAllText(Paths.MarkerPath, BuildMarker(source, size, hash), new UTF8Encoding(true));

                string writeReason;
                Registration.Write(out writeReason);

                return null;
            }
            catch (Exception ex)
            {
                return "更新失败：" + ex.Message;
            }
        }

        /// <summary>
        /// 创建开始菜单程序组、主程序桌面快捷方式与卸载程序快捷方式
        /// </summary>
        private static bool CreateShellShortcuts(out string reason)
        {
            reason = "";
            try
            {
                string exe = Paths.InstalledExe;

                if (!EnsureDirectory(Paths.StartMenuDir) || !EnsureDirectory(Paths.DesktopDir))
                {
                    reason = "无法创建开始菜单或桌面目录";
                    return false;
                }

                if (!Shortcut.Create(Paths.StartMenuShortcutPath, exe, "", Paths.InstallDir, exe, Text.MenuShortcutDescription))
                {
                    reason = "创建开始菜单快捷方式失败";
                    return false;
                }
                if (!Shortcut.Create(Paths.UninstallShortcutPath, exe, Constants.ArgUninstall, Paths.InstallDir, exe, Text.UninstallShortcutDescription))
                {
                    reason = "创建卸载程序快捷方式失败";
                    return false;
                }
                if (!Shortcut.Create(Paths.DesktopShortcutPath, exe, "", Paths.InstallDir, exe, Text.MenuShortcutDescription))
                {
                    reason = "创建桌面快捷方式失败";
                    return false;
                }

                string detail;
                if (!ShellShortcutsValid(out detail))
                {
                    reason = detail;
                    return false;
                }
                return true;
            }
            catch (Exception ex)
            {
                reason = ex.Message;
                return false;
            }
        }

        /// <summary>
        /// 校验开始菜单、卸载程序与桌面快捷方式是否均指向安装目录内的程序
        /// </summary>
        public static bool ShellShortcutsValid(out string detail)
        {
            detail = "";
            string target;
            string arguments;

            if (!Shortcut.Read(Paths.StartMenuShortcutPath, out target, out arguments)
                || !Paths.SamePath(target, Paths.InstalledExe))
            {
                detail = "开始菜单快捷方式无效";
                return false;
            }

            if (!Shortcut.Read(Paths.UninstallShortcutPath, out target, out arguments)
                || !Paths.SamePath(target, Paths.InstalledExe)
                || !string.Equals(arguments.Trim(), Constants.ArgUninstall, StringComparison.OrdinalIgnoreCase))
            {
                detail = "卸载程序快捷方式无效";
                return false;
            }

            if (!Shortcut.Read(Paths.DesktopShortcutPath, out target, out arguments)
                || !Paths.SamePath(target, Paths.InstalledExe))
            {
                detail = "桌面快捷方式无效";
                return false;
            }
            return true;
        }

        /// <summary>
        /// 删除开始菜单、卸载程序与桌面快捷方式，并清理已为空的程序组目录
        /// </summary>
        private static bool RemoveShellShortcuts()
        {
            bool removed = DeleteShortcutWithRetry(Paths.StartMenuShortcutPath);
            removed = DeleteShortcutWithRetry(Paths.UninstallShortcutPath) && removed;
            removed = DeleteShortcutWithRetry(Paths.DesktopShortcutPath) && removed;
            TryDeleteEmptyDirectory(Paths.StartMenuDir);

            DeleteShortcutWithRetry(Paths.LegacyStartMenuShortcutPath);
            DeleteShortcutWithRetry(Paths.LegacyUninstallShortcutPath);
            DeleteShortcutWithRetry(Paths.LegacyDesktopShortcutPath);
            TryDeleteEmptyDirectory(Paths.LegacyStartMenuDir);
            return true;
        }

        /// <summary>
        /// 删除快捷方式并重试，应对文件被资源管理器或安全软件短暂占用
        /// </summary>
        private static bool DeleteShortcutWithRetry(string path)
        {
            for (int attempt = 0; attempt < 5; attempt++)
            {
                if (Shortcut.Delete(path)) return true;
                Thread.Sleep(300);
            }
            return !File.Exists(path);
        }

        private static bool EnsureDirectory(string directory)
        {
            try
            {
                if (!Directory.Exists(directory)) Directory.CreateDirectory(directory);
                return Directory.Exists(directory);
            }
            catch { return false; }
        }

        private static void TryDeleteEmptyDirectory(string directory)
        {
            try
            {
                if (!Directory.Exists(directory)) return;
                if (Directory.GetFileSystemEntries(directory).Length == 0) Directory.Delete(directory, false);
            }
            catch { }
        }

        /// <summary>
        /// 安装失败时清理已产生的文件、快捷方式与注册表项，避免遗留不完整的安装内容
        /// </summary>
        private static void Rollback()
        {
            try { RemoveShellShortcuts(); } catch { }
            try { string reason; Registration.Remove(out reason); } catch { }
            try { DeleteShortcutWithRetry(Paths.ShortcutPath); } catch { }
            try
            {
                if (Directory.Exists(Paths.InstallDir))
                {
                    Shell.KillProcessesInDir(Paths.InstallDir);
                    DeleteDirectoryWithRetry(Paths.InstallDir);
                }
            }
            catch { }
        }

        /// <summary>
        /// 执行卸载。返回 null 表示成功，否则返回失败原因
        /// </summary>
        public static string Uninstall(int protectedProcessId)
        {
            try
            {
                try { Environment.CurrentDirectory = Path.GetTempPath(); } catch { }

                Shell.KillProcessesInDir(Paths.InstallDir, protectedProcessId);
                DeleteShortcutWithRetry(Paths.ShortcutPath);
                RemoveShellShortcuts();

                if (!Directory.Exists(Paths.InstallDir)) return FinishUninstall();

                bool runningInside = Paths.IsUnder(Paths.SelfExe, Paths.InstallDir);
                if (!runningInside)
                {
                    if (!DeleteDirectoryWithRetry(Paths.InstallDir)) return "安装目录删除失败，可能仍有程序在运行";
                    return FinishUninstall();
                }

                foreach (string file in Directory.GetFiles(Paths.InstallDir))
                {
                    if (Paths.SamePath(file, Paths.SelfExe)) continue;
                    try { File.Delete(file); } catch { }
                }
                foreach (string directory in Directory.GetDirectories(Paths.InstallDir))
                {
                    try { Directory.Delete(directory, true); } catch { }
                }
                ScheduleDirectoryRemoval(Paths.InstallDir);
                return FinishUninstall();
            }
            catch (Exception ex)
            {
                return ex.Message;
            }
        }

        /// <summary>
        /// 卸载收尾
        /// </summary>
        private static string FinishUninstall()
        {
            string reason;
            bool registryRemoved = Registration.Remove(out reason);

            string residue = CollectShortcutResidue();
            if (residue.Length > 0)
            {
                return "卸载后仍有残留：" + residue + (registryRemoved ? "" : "（" + reason + "）");
            }
            if (!registryRemoved) return reason;
            return null;
        }

        /// <summary>
        /// 以管理员权限执行卸载子流程，返回子进程退出码。
        /// </summary>
        public static int RunElevatedUninstall(int protectedProcessId, out bool started)
        {
            return Shell.RunElevatedSelf(
                Constants.ArgUninstallElevated + " " + protectedProcessId.ToString(CultureInfo.InvariantCulture),
                60000,
                out started);
        }

        /// <summary>
        /// 汇总快捷方式与注册表项的残留，无残留时返回空字符串。
        /// </summary>
        public static string CollectShortcutResidue()
        {
            List<string> residue = new List<string>();
            if (File.Exists(Paths.ShortcutPath)) residue.Add(Paths.ShortcutPath);
            if (File.Exists(Paths.StartMenuShortcutPath)) residue.Add(Paths.StartMenuShortcutPath);
            if (File.Exists(Paths.UninstallShortcutPath)) residue.Add(Paths.UninstallShortcutPath);
            if (File.Exists(Paths.DesktopShortcutPath)) residue.Add(Paths.DesktopShortcutPath);
            if (File.Exists(Paths.LegacyStartMenuShortcutPath)) residue.Add(Paths.LegacyStartMenuShortcutPath);
            if (File.Exists(Paths.LegacyUninstallShortcutPath)) residue.Add(Paths.LegacyUninstallShortcutPath);
            if (File.Exists(Paths.LegacyDesktopShortcutPath)) residue.Add(Paths.LegacyDesktopShortcutPath);
            if (Registration.Exists()) residue.Add(Registration.KeyFullPath);
            return string.Join("；", residue.ToArray());
        }

        public static string CollectUninstallResidue()
        {
            List<string> residue = new List<string>();
            if (Directory.Exists(Paths.InstallDir)) residue.Add(Paths.InstallDir);
            string shortcutResidue = CollectShortcutResidue();
            if (shortcutResidue.Length > 0) residue.Add(shortcutResidue);
            return string.Join("；", residue.ToArray());
        }

        /// <summary>
        /// 通过独立的隐藏命令进程延迟删除目录，规避运行中程序文件无法删除的限制。
        /// </summary>
        private static void ScheduleDirectoryRemoval(string directory)
        {
            string arguments = "/c ping 127.0.0.1 -n 5 >nul & rmdir /s /q \"" + directory + "\" & ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"" + directory + "\"";
            Shell.StartDetached("cmd.exe", arguments, true);
        }

        /// <summary>
        /// 删除目录并按固定间隔重试，应对短暂的文件占用。
        /// </summary>
        public static bool DeleteDirectoryWithRetry(string directory)
        {
            for (int attempt = 0; attempt < 12; attempt++)
            {
                try
                {
                    if (!Directory.Exists(directory)) return true;
                    ClearReadOnlyAttribute(directory);
                    Directory.Delete(directory, true);
                }
                catch { }
                if (!Directory.Exists(directory)) return true;
                Thread.Sleep(300);
            }
            return !Directory.Exists(directory);
        }

        /// <summary>
        /// 清除目录内文件的只读属性，避免残留文件阻止删除。
        /// </summary>
        private static void ClearReadOnlyAttribute(string directory)
        {
            try
            {
                foreach (string file in Directory.GetFiles(directory, "*", SearchOption.AllDirectories))
                {
                    try { File.SetAttributes(file, FileAttributes.Normal); } catch { }
                }
            }
            catch { }
        }

        public static bool WaitDirectoryRemoved(string directory, int timeoutMs)
        {
            DateTime deadline = DateTime.UtcNow.AddMilliseconds(timeoutMs);
            while (DateTime.UtcNow < deadline)
            {
                if (!Directory.Exists(directory)) return true;
                Thread.Sleep(300);
            }
            return !Directory.Exists(directory);
        }

        /// <summary>
        /// 创建或修复开机自启快捷方式，并回读校验目标与 -boot 参数。
        /// </summary>
        public static bool CreateStartupShortcut(out string reason)
        {
            reason = "";
            string destination = Paths.InstalledExe;
            try
            {
                if (!Directory.Exists(Paths.StartupDir)) Directory.CreateDirectory(Paths.StartupDir);

                if (!Shortcut.Create(Paths.ShortcutPath, destination, Constants.ArgBoot, Paths.InstallDir, destination, Text.ShortcutDescription))
                {
                    reason = "创建开机自启快捷方式失败";
                    return false;
                }

                string target;
                string arguments;
                if (!Shortcut.Read(Paths.ShortcutPath, out target, out arguments)
                    || !Paths.SamePath(target, destination)
                    || arguments.IndexOf(Constants.ArgBoot, StringComparison.OrdinalIgnoreCase) < 0)
                {
                    reason = "开机自启快捷方式校验失败";
                    return false;
                }
                return true;
            }
            catch (Exception ex)
            {
                reason = ex.Message;
                return false;
            }
        }

        /// <summary>
        /// 删除开机自启快捷方式，不存在时视为已关闭。
        /// </summary>
        public static bool RemoveStartupShortcut()
        {
            return DeleteShortcutWithRetry(Paths.ShortcutPath);
        }

        public static bool StartupShortcutValid(out string detail)
        {
            detail = "";
            string path = Paths.ShortcutPath;
            if (!File.Exists(path))
            {
                detail = "开机自启快捷方式不存在";
                return false;
            }
            string target;
            string arguments;
            if (!Shortcut.Read(path, out target, out arguments))
            {
                detail = "开机自启快捷方式无法读取";
                return false;
            }
            if (!Paths.SamePath(target, Paths.InstalledExe))
            {
                detail = "开机自启快捷方式指向了错误的位置";
                return false;
            }
            if (arguments.IndexOf(Constants.ArgBoot, StringComparison.OrdinalIgnoreCase) < 0)
            {
                detail = "开机自启快捷方式缺少后台启动参数";
                return false;
            }
            return true;
        }

        /// <summary>
        /// 修复开机自启快捷方式，必要时重新复制程序文件；同时重建开始菜单、桌面快捷方式与注册表卸载信息。
        /// </summary>
        public static string Repair()
        {
            try
            {
                if (!File.Exists(Paths.InstalledExe))
                {
                    return Install();
                }
                string shortcutReason;
                if (!CreateStartupShortcut(out shortcutReason)) return shortcutReason;

                string reason;
                if (!CreateShellShortcuts(out reason)) return reason;
                if (!Registration.Write(out reason)) return reason;
                return null;
            }
            catch (Exception ex)
            {
                return ex.Message;
            }
        }

        /// <summary>
        /// 启动安装目录内的程序并等待其就绪信号。
        /// </summary>
        public static bool LaunchInstalledWithHandshake()
        {
            string eventName = Constants.EventReadyPrefix + Process.GetCurrentProcess().Id;
            using (EventWaitHandle ready = new EventWaitHandle(false, EventResetMode.ManualReset, eventName))
            {
                try
                {
                    ProcessStartInfo info = new ProcessStartInfo(
                        Paths.InstalledExe,
                        Constants.ArgInstalled + " " + Process.GetCurrentProcess().Id.ToString(CultureInfo.InvariantCulture));
                    info.UseShellExecute = true;
#if !TESTBUILD
                    info.Verb = "runas";
#endif
                    info.WorkingDirectory = Paths.InstallDir;

                    using (Process process = Process.Start(info))
                    {
                        if (process == null) return false;
                        if (!ready.WaitOne(Constants.ChildReadyTimeoutMs)) return false;
                        return true;
                    }
                }
                catch
                {
                    return false;
                }
            }
        }

        public static void SignalReady(string parentIdText)
        {
            int parentId;
            if (!int.TryParse(parentIdText, NumberStyles.Integer, CultureInfo.InvariantCulture, out parentId)) return;
            string eventName = Constants.EventReadyPrefix + parentId.ToString(CultureInfo.InvariantCulture);
            try
            {
                using (EventWaitHandle handle = EventWaitHandle.OpenExisting(eventName))
                {
                    handle.Set();
                }
            }
            catch { }
        }
    }

    /// <summary>
    /// 探测与认证结果。
    /// </summary>
    internal sealed class PingOutcome
    {
        public bool Ok;
        public int RttMs = -1;
        public string Detail = "";
    }

    /// <summary>
    /// 网卡信息。
    /// </summary>
    internal sealed class NicInfo
    {
        public string Name = "";
        public string Description = "";
        public string Ip = "";
        public string Mac = "";
        public int Index;
    }

    /// <summary>
    /// 认证结果。
    /// </summary>
    internal sealed class AuthOutcome
    {
        public bool Ok;
        public string Raw = "";
        public string Url = "";
    }

    /// <summary>
    /// 网络探测与 Dr.COM eportal 认证。
    /// </summary>
    internal static class Net
    {
        [DllImport("iphlpapi.dll")]
        private static extern int GetBestInterface(uint destination, out uint bestIndex);

        /// <summary>
        /// 使用系统 ping 命令探测指定主机，可指定源地址。
        /// </summary>
        public static PingOutcome Ping(string host, int timeoutMs, string sourceIp)
        {
            PingOutcome outcome = new PingOutcome();
            if (string.IsNullOrEmpty(host))
            {
                outcome.Detail = "目标地址为空";
                return outcome;
            }

            StringBuilder arguments = new StringBuilder();
            arguments.Append("-n 1 -w ").Append(timeoutMs.ToString(CultureInfo.InvariantCulture));
            if (!string.IsNullOrEmpty(sourceIp)) arguments.Append(" -S ").Append(sourceIp);
            arguments.Append(" ").Append(host);

            string output;
            int exitCode;
            bool executed = Shell.Run("ping.exe", arguments.ToString(), timeoutMs + 5000, out output, out exitCode);
            if (!executed)
            {
                outcome.Detail = "无法执行 ping 命令";
                return outcome;
            }

            Match ttlMatch = Regex.Match(output, @"TTL[=\s]*\d+", RegexOptions.IgnoreCase);
            outcome.Ok = ttlMatch.Success;
            if (outcome.Ok)
            {
                Match timeMatch = Regex.Match(output, @"(\d+)\s*ms");
                if (timeMatch.Success) outcome.RttMs = int.Parse(timeMatch.Groups[1].Value, CultureInfo.InvariantCulture);
                outcome.Detail = "成功";
            }
            else
            {
                outcome.Detail = SummarizePingFailure(output);
            }
            return outcome;
        }

        private static string SummarizePingFailure(string output)
        {
            if (string.IsNullOrEmpty(output)) return "无响应";
            if (output.IndexOf("无法访问目标主机", StringComparison.Ordinal) >= 0) return "无法访问目标主机";
            if (output.IndexOf("请求超时", StringComparison.Ordinal) >= 0) return "请求超时";
            if (output.IndexOf("一般故障", StringComparison.Ordinal) >= 0) return "一般故障";
            if (output.IndexOf("传输失败", StringComparison.Ordinal) >= 0) return "传输失败";
            if (output.IndexOf("找不到主机", StringComparison.Ordinal) >= 0) return "无法解析主机名";
            return "无响应";
        }

        public static List<NicInfo> CandidateNics()
        {
            List<NicInfo> result = new List<NicInfo>();
            try
            {
                foreach (NetworkInterface adapter in NetworkInterface.GetAllNetworkInterfaces())
                {
                    if (adapter.NetworkInterfaceType == NetworkInterfaceType.Loopback) continue;
                    if (adapter.OperationalStatus != OperationalStatus.Up) continue;

                    string mac = adapter.GetPhysicalAddress().ToString().ToLowerInvariant();
                    try
                    {
                        IPInterfaceProperties properties = adapter.GetIPProperties();
                        int index = 0;
                        try { index = properties.GetIPv4Properties().Index; } catch { index = 0; }

                        foreach (UnicastIPAddressInformation address in properties.UnicastAddresses)
                        {
                            if (address.Address.AddressFamily != AddressFamily.InterNetwork) continue;
                            string ip = address.Address.ToString();
                            if (ip.StartsWith("169.254.", StringComparison.Ordinal)) continue;

                            NicInfo info = new NicInfo();
                            info.Name = adapter.Name;
                            info.Description = adapter.Description;
                            info.Ip = ip;
                            info.Mac = mac;
                            info.Index = index;
                            result.Add(info);
                        }
                    }
                    catch { }
                }
            }
            catch { }
            return result;
        }

        /// <summary>
        /// 查询到达指定地址的最佳接口索引，失败时返回 0。
        /// </summary>
        private static int BestInterfaceIndex(string gateway)
        {
            IPAddress address;
            if (!IPAddress.TryParse(gateway, out address)) return 0;
            try
            {
                uint index;
                int result = GetBestInterface(BitConverter.ToUInt32(address.GetAddressBytes(), 0), out index);
                if (result != 0) return 0;
                return (int)index;
            }
            catch { return 0; }
        }

        /// <summary>
        /// 查找能够访问网关的网卡。
        /// </summary>
        public static NicInfo FindGatewayNic(string gateway, int timeoutMs)
        {
            List<NicInfo> candidates = CandidateNics();
            if (candidates.Count == 0) return null;

            int bestIndex = BestInterfaceIndex(gateway);
            List<NicInfo> ordered = new List<NicInfo>();
            foreach (NicInfo nic in candidates)
            {
                if (nic.Index == bestIndex) ordered.Add(nic);
            }
            foreach (NicInfo nic in candidates)
            {
                if (nic.Index != bestIndex) ordered.Add(nic);
            }

            foreach (NicInfo nic in ordered)
            {
                if (string.IsNullOrEmpty(nic.Mac)) continue;
                PingOutcome outcome = Ping(gateway, timeoutMs, nic.Ip);
                if (outcome.Ok) return nic;
            }
            return null;
        }

        public static AuthOutcome Login(Config config, NicInfo nic)
        {
            AuthOutcome outcome = SendPortalRequest(BuildLoginUrl(config, nic), config);
            outcome.Ok = IsAuthSuccess(outcome.Raw);
            return outcome;
        }

        public static AuthOutcome Logout(Config config, NicInfo nic)
        {
            AuthOutcome outcome = SendPortalRequest(BuildLogoutUrl(config, nic), config);
            outcome.Ok = IsLogoutSuccess(outcome.Raw);
            return outcome;
        }

        public static string BuildLoginUrl(Config config, NicInfo nic)
        {
            StringBuilder builder = new StringBuilder();
            builder.Append("http://").Append(config.Gateway).Append(':').Append(config.PortalPort.ToString(CultureInfo.InvariantCulture));
            builder.Append(string.IsNullOrEmpty(config.PortalPath) ? "/eportal/portal/login" : config.PortalPath);
            builder.Append("?callback=").Append(Uri.EscapeDataString(config.Callback));
            builder.Append("&login_method=").Append(config.LoginMethod.ToString(CultureInfo.InvariantCulture));
            builder.Append("&user_account=").Append(Uri.EscapeDataString(config.Account + config.AccountSuffix));
            builder.Append("&user_password=").Append(Uri.EscapeDataString(config.Password));
            builder.Append("&wlan_user_ip=").Append(Uri.EscapeDataString(nic.Ip));
            builder.Append("&wlan_user_ipv6=");
            builder.Append("&wlan_user_mac=").Append(Uri.EscapeDataString(nic.Mac));
            builder.Append("&wlan_ac_ip=").Append(Uri.EscapeDataString(config.WlanAcIp));
            builder.Append("&wlan_ac_name=").Append(Uri.EscapeDataString(config.WlanAcName));
            builder.Append("&jsVersion=").Append(Uri.EscapeDataString(config.JsVersion));
            builder.Append("&terminal_type=1&lang=zh-cn&v=").Append(Uri.EscapeDataString(config.PortalV));
            return builder.ToString();
        }

        /// <summary>
        /// 构造注销请求地址。
        /// </summary>
        public static string BuildLogoutUrl(Config config, NicInfo nic)
        {
            StringBuilder builder = new StringBuilder();
            builder.Append("http://").Append(config.Gateway).Append(':').Append(config.PortalPort.ToString(CultureInfo.InvariantCulture));
            builder.Append(string.IsNullOrEmpty(config.LogoutPath) ? "/eportal/portal/logout" : config.LogoutPath);
            builder.Append("?callback=").Append(Uri.EscapeDataString(config.LogoutCallback));
            builder.Append("&login_method=").Append(config.LoginMethod.ToString(CultureInfo.InvariantCulture));
            builder.Append("&user_account=").Append(Uri.EscapeDataString(config.Account + config.AccountSuffix));
            builder.Append("&user_password=").Append(Uri.EscapeDataString(config.Password));
            builder.Append("&ac_logout=").Append(config.AcLogout.ToString(CultureInfo.InvariantCulture));
            builder.Append("&register_mode=").Append(config.RegisterMode.ToString(CultureInfo.InvariantCulture));
            builder.Append("&wlan_user_ip=").Append(Uri.EscapeDataString(nic.Ip));
            builder.Append("&wlan_user_ipv6=");
            builder.Append("&wlan_vlan_id=").Append(config.VlanId.ToString(CultureInfo.InvariantCulture));
            builder.Append("&wlan_user_mac=").Append(Uri.EscapeDataString(nic.Mac));
            builder.Append("&wlan_ac_ip=").Append(Uri.EscapeDataString(config.WlanAcIp));
            builder.Append("&wlan_ac_name=").Append(Uri.EscapeDataString(config.WlanAcName));
            builder.Append("&jsVersion=").Append(Uri.EscapeDataString(config.JsVersion));
            builder.Append("&v=").Append(Uri.EscapeDataString(config.PortalV));
            builder.Append("&lang=zh");
            return builder.ToString();
        }

        /// <summary>
        /// 认证请求超时（毫秒）。
        /// </summary>
        public static int RequestTimeoutMs(Config config)
        {
            if (config != null
                && config.ProbeTimeoutMs >= Constants.TimeoutMinMs
                && config.ProbeTimeoutMs <= Constants.TimeoutMaxMs)
            {
                return config.ProbeTimeoutMs;
            }
            return Constants.HttpTimeoutMs;
        }

        /// <summary>
        /// 发送 portal 请求并读取返回内容。
        /// </summary>
        private static AuthOutcome SendPortalRequest(string url, Config config)
        {
            AuthOutcome outcome = new AuthOutcome();
            outcome.Url = url;

            try
            {
                HttpWebRequest request = (HttpWebRequest)WebRequest.Create(url);
                request.Method = "GET";
                request.Timeout = RequestTimeoutMs(config);
                request.ReadWriteTimeout = RequestTimeoutMs(config);
                request.UserAgent = "Mozilla/5.0";
                request.Referer = "http://" + config.Gateway + ":" + config.PortalPort.ToString(CultureInfo.InvariantCulture) + "/eportal/";
                request.KeepAlive = false;
                request.Proxy = null;

                using (HttpWebResponse response = (HttpWebResponse)request.GetResponse())
                using (Stream stream = response.GetResponseStream())
                using (StreamReader reader = new StreamReader(stream, Encoding.UTF8))
                {
                    outcome.Raw = reader.ReadToEnd();
                }
                return outcome;
            }
            catch (WebException ex)
            {
                try
                {
                    using (WebResponse response = ex.Response)
                    {
                        if (response != null)
                        {
                            using (Stream stream = response.GetResponseStream())
                            using (StreamReader reader = new StreamReader(stream, Encoding.UTF8))
                            {
                                outcome.Raw = reader.ReadToEnd();
                            }
                        }
                    }
                }
                catch { }
                if (string.IsNullOrEmpty(outcome.Raw)) outcome.Raw = "请求失败：" + ex.Message;
                return outcome;
            }
            catch (Exception ex)
            {
                outcome.Raw = "请求失败：" + ex.Message;
                return outcome;
            }
        }

        /// <summary>
        /// 判定注销是否成功。
        /// </summary>
        public static bool IsLogoutSuccess(string raw)
        {
            if (string.IsNullOrEmpty(raw)) return false;
            if (Regex.IsMatch(raw, "\"result\"\\s*:\\s*1")) return true;
            if (raw.IndexOf("result=1", StringComparison.OrdinalIgnoreCase) >= 0) return true;
            if (raw.IndexOf("success", StringComparison.OrdinalIgnoreCase) >= 0) return true;
            if (raw.IndexOf("注销成功", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("已注销", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("未登录", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("尚未登录", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("not login", StringComparison.OrdinalIgnoreCase) >= 0) return true;
            return false;
        }

        /// <summary>
        /// 判定认证是否成功。
        /// </summary>
        public static bool IsAuthSuccess(string raw)
        {
            if (string.IsNullOrEmpty(raw)) return false;
            if (Regex.IsMatch(raw, "\"result\"\\s*:\\s*1")) return true;
            if (raw.IndexOf("result=1", StringComparison.OrdinalIgnoreCase) >= 0) return true;
            if (raw.IndexOf("success", StringComparison.OrdinalIgnoreCase) >= 0) return true;
            if (raw.IndexOf("认证成功", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("已经在线", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("已在线", StringComparison.Ordinal) >= 0) return true;
            if (raw.IndexOf("重复登录", StringComparison.Ordinal) >= 0) return true;
            return false;
        }
    }

    /// <summary>
    /// 无线网络设置检测。
    /// </summary>
    internal static class Wlan
    {
        private static bool _checked;
        private static bool _enabled;
        private static string _detail = "";

        /// <summary>
        /// 判断系统是否启用了随机硬件地址。
        /// </summary>
        public static bool MacRandomizationEnabled()
        {
            if (_checked) return _enabled;
            _checked = true;

            string output;
            int exitCode;
            bool executed = Shell.Run("netsh.exe", "wlan show settings", 8000, out output, out exitCode);
            if (!executed)
            {
                _detail = "无法执行 netsh wlan show settings";
                return false;
            }
            _enabled = ParseMacRandomization(output, out _detail);
            return _enabled;
        }

        public static string Detail
        {
            get { return _detail; }
        }

        /// <summary>
        /// 从 netsh wlan show settings 的输出中解析 MAC 随机化状态。
        /// </summary>
        public static bool ParseMacRandomization(string output, out string detail)
        {
            detail = "";
            if (string.IsNullOrEmpty(output)) return false;

            bool enabled = false;
            string[] lines = output.Split(new string[] { "\r\n", "\n" }, StringSplitOptions.RemoveEmptyEntries);
            foreach (string rawLine in lines)
            {
                string line = rawLine.Trim();
                if (line.Length == 0) continue;

                bool mentionsRandom = line.IndexOf("random", StringComparison.OrdinalIgnoreCase) >= 0
                                      || line.IndexOf("随机") >= 0;
                if (!mentionsRandom) continue;

                string lower = line.ToLowerInvariant();
                if (lower.IndexOf("disabled", StringComparison.Ordinal) >= 0
                    || lower.IndexOf("禁用", StringComparison.Ordinal) >= 0
                    || lower.IndexOf("未启用", StringComparison.Ordinal) >= 0
                    || lower.IndexOf("关闭", StringComparison.Ordinal) >= 0)
                {
                    continue;
                }
                if (lower.IndexOf("enabled", StringComparison.Ordinal) >= 0
                    || lower.IndexOf("启用", StringComparison.Ordinal) >= 0
                    || lower.IndexOf("开启", StringComparison.Ordinal) >= 0
                    || line.EndsWith("开", StringComparison.Ordinal))
                {
                    enabled = true;
                    detail = line;
                }
            }
            return enabled;
        }
    }

    /// <summary>
    /// 托盘菜单回调。
    /// </summary>
    internal sealed class TrayActions
    {
        public Action Toggle;
        public Action AuthenticateNow;
        public Action Exit;

        public TrayActions(Action toggle, Action authenticateNow, Action exit)
        {
            Toggle = toggle;
            AuthenticateNow = authenticateNow;
            Exit = exit;
        }
    }

    /// <summary>
    /// 系统托盘图标与右键菜单。
    /// </summary>
    internal static class TrayIcon
    {
        private const int StatusRefreshMs = 3000;
        private const int TipMaxLength = 63;

        private static TrayActions _actions;
        private static NotifyIcon _icon;
        private static ContextMenuStrip _menu;
        private static ToolStripMenuItem _statusItem;
        private static ToolStripMenuItem _detailItem;
        private static ToolStripMenuItem _toggleItem;
        private static System.Windows.Forms.Timer _timer;
        private static SynchronizationContext _context;

        // 托盘刷新与文件写入频率不同步，按时间戳缓存上次读到的值
        private static DateTime _configStamp = DateTime.MinValue;
        private static DateTime _stateStamp = DateTime.MinValue;
        private static bool _cachedEnabled;
        private static bool _cachedProbeOk;
        private static string _cachedProbeTime = "";
        private static string _cachedAuthTime = "";
        private static string _cachedAuthResult = "";

        /// <summary>
        /// 加载托盘图标。
        /// </summary>
        public static Icon LoadIcon()
        {
            try
            {
                Icon extracted = Icon.ExtractAssociatedIcon(Paths.SelfExe);
                if (extracted != null) return extracted;
            }
            catch { }

            return SystemIcons.Application;
        }

        /// <summary>
        /// 构建右键菜单。
        /// </summary>
        public static ContextMenuStrip BuildMenu()
        {
            ContextMenuStrip menu = new ContextMenuStrip();

            _statusItem = new ToolStripMenuItem(Text.TrayStatusDisabled);
            _statusItem.Enabled = false;
            _detailItem = new ToolStripMenuItem(Text.TrayNoAuthYet);
            _detailItem.Enabled = false;
            _toggleItem = new ToolStripMenuItem(Text.TrayToggleOn);

            menu.Items.Add(_statusItem);
            menu.Items.Add(_detailItem);
            menu.Items.Add(new ToolStripSeparator());
            menu.Items.Add(CreateItem(Text.TrayAuthNow, OnAuthenticateNow));
            menu.Items.Add(_toggleItem);
            menu.Items.Add(CreateItem(Text.TrayOpenMenu, OnOpenMenu));
            menu.Items.Add(CreateItem(Text.TrayOpenLog, OnOpenLog));
            menu.Items.Add(new ToolStripSeparator());
            menu.Items.Add(CreateItem(Text.TrayExit, OnExit));

            _toggleItem.Click += OnToggle;
            return menu;
        }

        /// <summary>
        /// 显示托盘图标并进入消息循环，直至用户选择退出。
        /// </summary>
        public static void Run(TrayActions actions)
        {
            _actions = actions;

            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);

            using (ApplicationContext context = new ApplicationContext())
            {
                Icon trayIcon = null;
                _menu = BuildMenu();

                _icon = new NotifyIcon();
                trayIcon = LoadIcon();
                _icon.Icon = trayIcon;
                _icon.Text = Constants.DisplayName;
                _icon.ContextMenuStrip = _menu;
                _icon.DoubleClick += OnOpenMenu;
                _icon.Visible = true;

                _timer = new System.Windows.Forms.Timer();
                _timer.Interval = StatusRefreshMs;
                _timer.Tick += OnTimerTick;
                _timer.Start();
                RefreshStatus();

                _context = SynchronizationContext.Current;

                Application.Run(context);

                _context = null;
                _timer.Stop();
                _icon.Visible = false;
                _icon.Dispose();
                _menu.Dispose();
                _timer.Dispose();
                if (trayIcon != null) trayIcon.Dispose();
                _icon = null;
            }
        }

        /// <summary>
        /// 弹出 Windows 通知（气球提示形式，Win10/11 归入通知中心）。
        /// </summary>
        public static void Notify(string title, string text, ToolTipIcon icon)
        {
            if (_context == null)
            {
                ShowBalloon(title, text, icon);
                return;
            }
            _context.Post(state =>
            {
                object[] args = (object[])state;
                ShowBalloon((string)args[0], (string)args[1], (ToolTipIcon)args[2]);
            }, new object[] { title, text, icon });
        }

        private static void ShowBalloon(string title, string text, ToolTipIcon icon)
        {
            NotifyIcon target = _icon;
            if (target == null) return;
            try
            {
                string body = text == null ? "" : text;
                if (body.Length > Constants.NotifyTextLimit)
                {
                    body = body.Substring(0, Constants.NotifyTextLimit) + "...";
                }
                target.BalloonTipTitle = title;
                target.BalloonTipText = body;
                target.BalloonTipIcon = icon;
                target.ShowBalloonTip(Constants.NotifyVisibleMs);
            }
            catch { }
        }

        private static ToolStripMenuItem CreateItem(string text, EventHandler handler)
        {
            ToolStripMenuItem item = new ToolStripMenuItem(text);
            item.Click += handler;
            return item;
        }

        private static void OnTimerTick(object sender, EventArgs e)
        {
            RefreshStatus();
        }

        /// <summary>
        /// 从配置与运行状态文件刷新托盘提示与菜单文本。
        /// </summary>
        private static void RefreshStatus()
        {
            try
            {
                DateTime configStamp = File.GetLastWriteTimeUtc(Paths.ConfigPath);
                if (configStamp != _configStamp)
                {
                    Config config = Config.Load(Paths.ConfigPath);
                    _cachedEnabled = config != null && config.Enabled;
                    _configStamp = configStamp;
                }
                bool enabled = _cachedEnabled;

                DateTime stateStamp = File.GetLastWriteTimeUtc(Paths.StatePath);
                if (stateStamp != _stateStamp)
                {
                    RuntimeState state = RuntimeState.Load(Paths.StatePath);
                    _cachedProbeOk = state.LastProbeOk;
                    _cachedProbeTime = state.LastProbeTime == null ? "" : state.LastProbeTime;
                    _cachedAuthTime = state.LastAuthTime == null ? "" : state.LastAuthTime;
                    _cachedAuthResult = state.LastAuthResult == null ? "" : state.LastAuthResult;
                    _stateStamp = stateStamp;
                }

                string networkText = string.IsNullOrEmpty(_cachedProbeTime)
                    ? Text.TrayNetworkUnknown
                    : (_cachedProbeOk ? Text.TrayNetworkOk : Text.TrayNetworkDown);

                if (_statusItem != null)
                {
                    _statusItem.Text = (enabled ? Text.TrayStatusEnabled : Text.TrayStatusDisabled) + "    " + networkText;
                }
                if (_detailItem != null)
                {
                    _detailItem.Text = Daemon.WorkerAlive
                        ? (string.IsNullOrEmpty(_cachedAuthTime)
                            ? Text.TrayNoAuthYet
                            : "上次认证：" + _cachedAuthTime + "（" + _cachedAuthResult + "）")
                        : Text.TrayStatusStopped;
                }
                if (_toggleItem != null)
                {
                    _toggleItem.Text = enabled ? Text.TrayToggleOff : Text.TrayToggleOn;
                }
                if (_icon != null)
                {
                    string tip = Constants.DisplayName + " " + (enabled ? "守护中" : "已关闭") + " / " + networkText;
                    _icon.Text = tip.Length > TipMaxLength ? tip.Substring(0, TipMaxLength) : tip;
                }
            }
            catch { }
        }

        private static void OnToggle(object sender, EventArgs e)
        {
            if (_actions == null || _actions.Toggle == null) return;
            _actions.Toggle();
            RefreshStatus();
        }

        private static void OnAuthenticateNow(object sender, EventArgs e)
        {
            if (_actions == null || _actions.AuthenticateNow == null) return;
            _actions.AuthenticateNow();
        }

        private static void OnOpenMenu(object sender, EventArgs e)
        {
            if (Shell.MutexExists(Constants.MutexUi))
            {
                MessageBox.Show(Text.TrayUiRunning, Constants.DisplayName, MessageBoxButtons.OK, MessageBoxIcon.Information);
                return;
            }
            Shell.StartDetached(Paths.InstalledExe, "", false);
        }

        private static void OnOpenLog(object sender, EventArgs e)
        {
            if (!File.Exists(Paths.LogPath))
            {
                MessageBox.Show(Text.TrayLogMissing, Constants.DisplayName, MessageBoxButtons.OK, MessageBoxIcon.Information);
                return;
            }
            Shell.StartDetached(Paths.LogPath, "", false);
        }

        private static void OnExit(object sender, EventArgs e)
        {
            if (_actions != null && _actions.Exit != null) _actions.Exit();
            Application.ExitThread();
        }
    }

    /// <summary>
    /// 后台守护进程。
    /// </summary>
    internal static class Daemon
    {
        private static readonly ManualResetEvent StopEvent = new ManualResetEvent(false);
        private static readonly AutoResetEvent WakeEvent = new AutoResetEvent(false);
        private static readonly EventWaitHandle ExternalWake = CreateExternalWake();
        private static readonly WaitHandle[] WaitHandles = new WaitHandle[] { StopEvent, WakeEvent, ExternalWake };

        /// <summary>
        /// 创建供菜单进程唤醒用的命名事件
        /// </summary>
        private static EventWaitHandle CreateExternalWake()
        {
            try { return new EventWaitHandle(false, EventResetMode.AutoReset, Constants.EventWakeDaemon); }
            catch { return new ManualResetEvent(false); }
        }

        private static volatile bool _authNowRequested;
        private static volatile bool _workerAlive;

        private static bool _reconnectQuiet;

        private static bool _recoveryPending;

        /// <summary>
        /// 后台探测线程是否仍在运行，供托盘状态展示使用。
        /// </summary>
        public static bool WorkerAlive { get { return _workerAlive; } }

        public static int Run()
        {
            ConsoleHelper.HideWindow();

            bool createdNew;
            using (Mutex mutex = new Mutex(true, Constants.MutexDaemon, out createdNew))
            {
                if (!createdNew)
                {
                    Logger.Warn("已有守护进程在运行，本次启动退出");
                    return 0;
                }

                try
                {
                    Config initial = Config.Load(Paths.ConfigPath);
                    if (initial == null || string.IsNullOrEmpty(initial.Account))
                    {
                        Logger.Configure(true, "problem");
                        Logger.Warn("未找到登录账号，后台守护未启动");
                        return 0;
                    }

                    Thread worker = new Thread(WorkerLoop);
                    worker.IsBackground = true;
                    worker.Start();

                    TrayIcon.Run(new TrayActions(OnToggle, OnAuthenticateNow, OnExit));

                    StopEvent.Set();
                    worker.Join(Constants.ProcessKillWaitMs);

                    int closed = Shell.KillProcessesInDir(Paths.InstallDir, 0);
                    if (closed > 0)
                    {
                        Logger.Warn("后台守护已退出，同时关闭 " + closed + " 个主菜单窗口");
                    }
                    return 0;
                }
                catch (Exception ex)
                {
                    Logger.Error("守护进程异常退出：" + ex.Message);
                    return 1;
                }
                finally
                {
                    try { mutex.ReleaseMutex(); } catch { }
                }
            }
        }

        /// <summary>
        /// 托盘菜单：切换自动登录开关。
        /// </summary>
        private static void OnToggle()
        {
            try
            {
                Config config = Config.Load(Paths.ConfigPath);
                if (config == null) return;
                config.Enabled = !config.Enabled;
                config.Save(Paths.ConfigPath);
                Logger.Info(config.Enabled ? "托盘菜单：已开启自动登录" : "托盘菜单：已关闭自动登录");
                WakeEvent.Set();
            }
            catch (Exception ex)
            {
                Logger.Error("切换自动登录失败：" + ex.Message);
            }
        }

        /// <summary>
        /// 托盘菜单：立即执行一次重新认证。
        /// </summary>
        private static void OnAuthenticateNow()
        {
            _authNowRequested = true;
            WakeEvent.Set();
        }

        /// <summary>
        /// 托盘菜单：退出后台守护。
        /// </summary>
        private static void OnExit()
        {
            StopEvent.Set();
        }

        /// <summary>
        /// 后台探测线程入口。
        /// </summary>
        private static void WorkerLoop()
        {
            _workerAlive = true;
            try
            {
                Loop();
            }
            catch (Exception ex)
            {
                Logger.Error("后台探测线程异常停止：" + ex.Message);
            }
            finally
            {
                _workerAlive = false;
            }
        }

        /// <summary>
        /// 主循环：探测外网，失败时校验网关并重新认证。
        /// </summary>
        private static void Loop()
        {
            string configPath = Paths.ConfigPath;
            string statePath = Paths.StatePath;

            Config config = Config.Load(configPath);
            if (config == null || string.IsNullOrEmpty(config.Account))
            {
                Logger.Configure(true, "problem");
                Logger.Warn("未找到登录账号，后台守护未启动");
                return;
            }

            Logger.Configure(config.LogEnabled, config.LogLevelText, config.LogMaxLines);
            Logger.Info("守护进程启动，探测 " + config.ProbeHost + " 每 " + config.ProbeIntervalSec + " 秒");
            if (Wlan.MacRandomizationEnabled())
            {
                Logger.Info("检测到系统已开启随机硬件地址，可能导致认证掉线");
            }

            DateTime stamp = File.GetLastWriteTimeUtc(configPath);
            RuntimeState state = RuntimeState.Load(statePath);
            state.DaemonStarted = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture);
            state.Save(statePath);

            bool lastProbeOk = state.LastProbeOk;
            bool firstRound = true;

            while (true)
            {
                DateTime currentStamp = File.GetLastWriteTimeUtc(configPath);
                if (currentStamp != stamp)
                {
                    Config reloaded = Config.Load(configPath);
                    if (reloaded != null)
                    {
                        config = reloaded;
                        Logger.Configure(config.LogEnabled, config.LogLevelText, config.LogMaxLines);
                        Logger.Info("配置文件已重新加载");
                    }
                    stamp = currentStamp;
                }

                if (_authNowRequested)
                {
                    _authNowRequested = false;
                    Logger.Info("收到托盘菜单的手动认证请求");
                    string manualReason;
                    bool manualOk = TryReauthenticate(config, state, statePath, out manualReason);
                    ReportAuthResult(manualOk, manualReason, config, true);
                    if (WaitForNextRound(config.ProbeIntervalSec * 1000)) return;
                    continue;
                }

                if (!config.Enabled)
                {
                    if (WaitForNextRound(Constants.DaemonIdlePollMs)) return;
                    continue;
                }

                PingOutcome probe = Net.Ping(config.ProbeHost, config.ProbeTimeoutMs, null);
                state.LastProbeOk = probe.Ok;
                state.LastProbeTime = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture);
                state.LastProbeDetail = probe.Detail;
                state.Save(statePath);

                if (probe.Ok)
                {
                    if (!firstRound && !lastProbeOk)
                    {
                        Logger.Warn("网络已恢复正常（探测 " + config.ProbeHost + " 成功）");
                    }
                    else
                    {
                        Logger.Info("探测 " + config.ProbeHost + " 成功，耗时 " + probe.RttMs + " 毫秒");
                    }
                    if (ShouldNotifyRecovery(false, _reconnectQuiet, true) && _recoveryPending)
                    {
                        _recoveryPending = false;
                        _reconnectQuiet = false;
                        Logger.Warn("推送认证通知：网络已恢复（登录成功且探测确认）");
                        TrayIcon.Notify(Text.NotifyAuthTitle, Text.NotifyAuthOkText, ToolTipIcon.Info);
                    }
                    lastProbeOk = true;
                    firstRound = false;
                    if (WaitForNextRound(config.ProbeIntervalSec * 1000)) return;
                    continue;
                }

                firstRound = false;
                lastProbeOk = false;
                Logger.Warn("探测 " + config.ProbeHost + " 失败：" + probe.Detail);

                string failReason;
                bool authenticated = TryReauthenticate(config, state, statePath, out failReason);
                ReportAuthResult(authenticated, failReason, config, false);
                int waitMs = (authenticated ? config.ProbeIntervalSec : config.RetryIntervalSec) * 1000;
                if (WaitForNextRound(waitMs)) return;
            }
        }

        /// <summary>
        /// 第一阶段一轮内的认证尝试次数，取 retry_count 配置；配置低于下限时按下限执行。
        /// </summary>
        public static int AttemptsFor(Config config)
        {
            if (config == null || config.RetryCount < Constants.RetryCountMin) return Constants.RetryCountMin;
            return config.RetryCount;
        }

        /// <summary>
        /// 校验网关并提交重新认证，返回是否成功并输出失败原因。
        /// </summary>
        private static bool TryReauthenticate(Config config, RuntimeState state, string statePath, out string failReason)
        {
            failReason = "";

            PingOutcome gateway = Net.Ping(config.Gateway, config.GatewayTimeoutMs, null);
            if (!gateway.Ok)
            {
                failReason = "网关 " + config.Gateway + " 不可达（" + gateway.Detail + "）";
                Logger.Warn(failReason + "，跳过本轮认证");
                return false;
            }

            NicInfo nic = Net.FindGatewayNic(config.Gateway, config.GatewayTimeoutMs);
            if (nic == null)
            {
                failReason = "未找到可访问网关的网卡";
                Logger.Warn(failReason + "，跳过本轮认证");
                return false;
            }

            state.NicIp = nic.Ip;
            state.NicMac = nic.Mac;
            state.Save(statePath);

            bool authenticated = false;
            int attempts = AttemptsFor(config);
            for (int attempt = 0; attempt < attempts && !authenticated; attempt++)
            {
                AuthOutcome auth = Net.Login(config, nic);
                state.LastAuthTime = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture);
                state.LastAuthResult = auth.Ok ? "成功" : Truncate(auth.Raw, 200);
                state.Save(statePath);

                if (auth.Ok)
                {
                    Logger.Warn("重新认证成功（网卡 " + nic.Ip + "，MAC " + nic.Mac + "）");
                    authenticated = true;
                }
                else
                {
                    Logger.Warn("重新认证失败（第 " + (attempt + 1) + "/" + attempts + " 次）：" + Truncate(auth.Raw, 500));
                    failReason = Truncate(auth.Raw, 120);
                    if (attempt + 1 < attempts && StopEvent.WaitOne(config.AuthRetryDelayMs))
                    {
                        failReason = "守护进程已停止";
                        return false;
                    }
                }
            }

            if (!authenticated)
            {
                Logger.Error("本轮认证全部失败");
                if (string.IsNullOrEmpty(failReason)) failReason = "服务端无有效返回";
            }
            return authenticated;
        }

        /// <summary>
        /// 判断本次结果是否需要推送通知。
        /// </summary>
        public static bool ShouldNotify(bool ok, bool quiet, bool force)
        {
            if (ok) return true;
            return force || !quiet;
        }

        /// <summary>
        /// 判断恢复通知是否可以推送。
        /// </summary>
        public static bool ShouldNotifyRecovery(bool force, bool quiet, bool probeOk)
        {
            if (force) return true;
            return quiet && probeOk;
        }

        /// <summary>
        /// 推送认证结果通知。
        /// </summary>
        private static void ReportAuthResult(bool ok, string failReason, Config config, bool force)
        {
            if (ok)
            {
                if (force)
                {
                    _reconnectQuiet = false;
                    _recoveryPending = false;
                    Logger.Warn("推送认证通知：成功（手动触发，立即反馈）");
                    TrayIcon.Notify(Text.NotifyAuthTitle, Text.NotifyAuthOkText, ToolTipIcon.Info);
                    return;
                }

                if (_reconnectQuiet && !_recoveryPending)
                {
                    _recoveryPending = true;
                    Logger.Warn("重新认证成功，等待探测确认网络恢复后再提示");
                }
                return;
            }

            if (!ShouldNotify(false, _reconnectQuiet, force))
            {
                Logger.Info("静默期内不再推送失败通知");
                return;
            }
            _reconnectQuiet = true;

            string reason = string.IsNullOrEmpty(failReason) ? "无返回内容" : failReason;
            Logger.Warn("推送认证通知：失败（此后进入静默，仅登录成功时解除）");
            TrayIcon.Notify(Text.NotifyAuthTitle,
                string.Format(Text.NotifyAuthFailFormat, reason, config.RetryIntervalSec.ToString(CultureInfo.InvariantCulture)),
                ToolTipIcon.Warning);
        }

        /// <summary>
        /// 等待下一轮探测，期间可被停止信号、命名唤醒事件或托盘菜单中断。
        /// </summary>
        private static bool WaitForNextRound(int milliseconds)
        {
            return WaitHandle.WaitAny(WaitHandles, milliseconds) == 0;
        }

        private static string Truncate(string value, int maxLength)
        {
            if (string.IsNullOrEmpty(value)) return "";
            string singleLine = value.Replace("\r", " ").Replace("\n", " ");
            return singleLine.Length <= maxLength ? singleLine : singleLine.Substring(0, maxLength) + "...";
        }
    }

    /// <summary>
    /// 控制台窗口操作。
    /// </summary>
    internal static class ConsoleHelper
    {
        private const int SwHide = 0;

        [DllImport("kernel32.dll")]
        private static extern IntPtr GetConsoleWindow();

        [DllImport("user32.dll")]
        private static extern bool ShowWindow(IntPtr handle, int command);

        /// <summary>
        /// 清空控制台。
        /// </summary>
        public static void Clear()
        {
            try { Console.Clear(); } catch { }
        }

        /// <summary>
        /// 隐藏控制台窗口，用于后台守护模式。
        /// </summary>
        public static void HideWindow()
        {
            try
            {
                IntPtr handle = GetConsoleWindow();
                if (handle != IntPtr.Zero) ShowWindow(handle, SwHide);
            }
            catch { }
        }
    }

    /// <summary>
    /// 主菜单与各子功能界面。
    /// </summary>
    internal static class Ui
    {
        public static int RunMenu()
        {
            bool createdNew;
            using (Mutex mutex = new Mutex(true, Constants.MutexUi, out createdNew))
            {
                if (!createdNew)
                {
                    Console.WriteLine("程序已在另一个窗口运行。");
                    Thread.Sleep(2000);
                    return 0;
                }

                try
                {
                    while (true)
                    {
                        ConsoleHelper.Clear();
                        PrintMenu();

                        char key = Input.ReadKey();
                        if (key == 'Q' || key == 'q' || key == 27) return 0;
                        if (key == '\0') return 0;

                        switch (key)
                        {
                            case '1':
                                ToggleEnabled();
                                break;
                            case '2':
                                ChangeAccount();
                                break;
                            case '3':
                                EditConfigMenu();
                                break;
                            case '4':
                                RunDiagnostics();
                                break;
                            case '5':
                                LogoutFromMenu();
                                break;
                            case '6':
                                AutoStartMenu();
                                break;
                            case '0':
                                if (UninstallFromMenu()) return 0;
                                break;
                            default:
                                break;
                        }
                    }
                }
                finally
                {
                    try { mutex.ReleaseMutex(); } catch { }
                }
            }
        }

        private static void PrintMenu()
        {
            Console.WriteLine(Text.Banner);
            Console.WriteLine();
            Console.WriteLine(Text.Intro);
            Console.WriteLine();

            Config config = Config.Load(Paths.ConfigPath);
            RuntimeState state = RuntimeState.Load(Paths.StatePath);
            bool daemonRunning = Shell.MutexExists(Constants.MutexDaemon);

            string enabledText = config != null && config.Enabled ? Text.WordEnabled : Text.WordDisabled;
            string daemonText = daemonRunning ? Text.WordDaemonRunning : (config != null && config.Enabled ? Text.WordDaemonRestart : Text.WordDaemonStopped);
            string networkText = state.LastProbeOk ? Text.WordNetworkOk : Text.WordNetworkDown;
            string accountText = config == null || string.IsNullOrEmpty(config.Account) ? Text.WordNotConfigured : config.Account;

            Console.WriteLine(string.Format(Text.MenuStatusFormat, enabledText, daemonText, networkText));
            if (config != null)
            {
                Console.WriteLine(string.Format(Text.MenuAccountFormat, accountText));
            }
            if (!string.IsNullOrEmpty(state.LastAuthTime))
            {
                Console.WriteLine(string.Format(Text.MenuLastAuthFormat, state.LastAuthTime, state.LastAuthResult));
            }
            if (Wlan.MacRandomizationEnabled())
            {
                Console.WriteLine();
                Console.WriteLine(Text.MenuMacRandomHint1);
                Console.WriteLine(Text.MenuMacRandomHint2);
            }
            Console.WriteLine();
            Console.WriteLine(Text.MenuSectionTitle);
            Console.WriteLine(Text.MenuItemToggle);
            Console.WriteLine(Text.MenuItemAccount);
            Console.WriteLine(Text.MenuItemConfig);
            Console.WriteLine(Text.MenuItemDiagnose);
            Console.WriteLine(Text.MenuItemLogout);
            Console.WriteLine(Text.MenuItemAutoStart);
            Console.WriteLine(Text.MenuItemUninstall);
            Console.WriteLine();
            Console.Write("  请按数字键选择（按 Q 退出）> ");
        }

        /// <summary>
        /// 选项 1：切换自动登录开关，并同步守护进程状态。
        /// </summary>
        private static void ToggleEnabled()
        {
            Config config = Config.Load(Paths.ConfigPath);
            if (config == null)
            {
                BeginPage(Text.Banner);
                Console.WriteLine("  配置文件不存在，请先完成账号配置。");
                WaitBack("按任意键返回主菜单...");
                return;
            }

            BeginPage(Text.Banner);
            if (config.Enabled)
            {
                Console.WriteLine(Text.AutoAuthTurningOff);
                Console.WriteLine();
                config.Enabled = false;
                config.Save(Paths.ConfigPath);
                Shell.WakeDaemon();
                Console.WriteLine("  " + Text.AutoAuthStopped);
            }
            else
            {
                Console.WriteLine(Text.AutoAuthTurningOn);
                Console.WriteLine();
                config.Enabled = true;
                config.Save(Paths.ConfigPath);

                if (!Shell.WakeDaemon() && !Shell.StartDaemon())
                {
                    Console.WriteLine("  启动后台守护失败，请确认程序文件完整。");
                    WaitBack("按任意键返回主菜单...");
                    return;
                }

                bool started = false;
                DateTime deadline = DateTime.UtcNow.AddMilliseconds(Constants.MutexWaitMs);
                while (DateTime.UtcNow < deadline)
                {
                    if (Shell.MutexExists(Constants.MutexDaemon)) { started = true; break; }
                    Thread.Sleep(200);
                }
                Console.WriteLine(started
                    ? Text.AutoAuthOnRunning
                    : Text.AutoAuthOnNotReady);
            }
            WaitBack("按任意键返回主菜单...");
        }

        /// <summary>
        /// 选项 2：修改账号与密码。
        /// </summary>
        private static void ChangeAccount()
        {
            Config config = Config.Load(Paths.ConfigPath);
            if (config == null) config = new Config();

            if (!PromptAccount(config, false)) return;
            config.Save(Paths.ConfigPath);

            BeginPage(Text.Banner);
            Console.WriteLine("  正在更新配置并唤醒后台守护...");
            Console.WriteLine();

            if (!Shell.WakeDaemon() && config.Enabled)
            {
                Shell.StartDaemon();
            }

            Console.WriteLine("  账号信息已更新。");
            WaitBack("按任意键返回主菜单...");
        }

        /// <summary>
        /// 账号、密码、运营商选择与回显确认流程，四个步骤各占一页。
        /// </summary>
        public static bool PromptAccount(Config config, bool firstTime)
        {
            while (true)
            {
                BeginPage(Text.AccountSetupTitle);
                if (firstTime)
                {
                    Console.WriteLine("  " + Text.ConfigMissing);
                    Console.WriteLine();
                }

                string account = Input.ReadLine(Text.AccountPrompt);
                if (string.IsNullOrEmpty(account))
                {
                    Console.WriteLine();
                    Console.WriteLine("  账号不能为空。");
                    WaitBack(Text.AccountRetry);
                    continue;
                }

                BeginPage(Text.AccountSetupTitle);

                string password = Input.ReadPassword(Text.PasswordPrompt);
                if (string.IsNullOrEmpty(password))
                {
                    Console.WriteLine();
                    Console.WriteLine("  密码不能为空。");
                    WaitBack(Text.AccountRetry);
                    continue;
                }

                int ispIndex = Isp.IndexOfSuffix(config.AccountSuffix);

                BeginPage(Text.AccountSetupTitle);
                Console.WriteLine(Text.AccountStepIsp);
                Console.WriteLine();
                for (int i = Isp.Min; i <= Isp.Max; i++)
                {
                    Console.WriteLine(string.Format(Text.IspOptionFormat, i, Isp.Name(i)));
                }
                Console.WriteLine();
                Console.WriteLine(string.Format(Text.IspCurrentFormat, Isp.Name(ispIndex)));
                Console.WriteLine();
                Console.Write(Text.IspPrompt);

                char ispKey = Input.ReadKey();
                Console.WriteLine();
                if (ispKey != '\r' && ispKey != '\n')
                {
                    int parsed;
                    if (!int.TryParse(ispKey.ToString(CultureInfo.InvariantCulture), NumberStyles.Integer, CultureInfo.InvariantCulture, out parsed)
                        || !Isp.IsValidIndex(parsed))
                    {
                        Console.WriteLine(Text.IspInvalidKey);
                        WaitBack(Text.AccountRetry);
                        continue;
                    }
                    ispIndex = parsed;
                }

                string suffix = Isp.Suffix(ispIndex);

                BeginPage(Text.AccountSetupTitle);
                Console.WriteLine(Text.AccountStepConfirm);
                Console.WriteLine();
                Console.WriteLine("  账号：" + account);
                Console.WriteLine("  密码：" + password);
                Console.WriteLine(string.Format(Text.AccountConfirmIspFormat, Isp.Name(ispIndex)));
                Console.WriteLine();

                string confirm = Input.ReadLine(Text.ConfirmPrompt);
                if (string.Equals(confirm, "N", StringComparison.OrdinalIgnoreCase)) continue;

                config.Account = account;
                config.Password = password;
                config.AccountSuffix = suffix;
                return true;
            }
        }

        /// <summary>
        /// 选项 3：编辑配置。
        /// </summary>
        private static void EditConfigMenu()
        {
            while (true)
            {
                Config config = Config.Load(Paths.ConfigPath);
                if (config == null)
                {
                    BeginPage(Text.ConfigEditTitle);
                    Console.WriteLine(Text.ConfigMissingFile);
                    WaitBack("按任意键返回主菜单...");
                    return;
                }

                BeginPage(Text.ConfigEditTitle);
                Console.WriteLine(Text.ConfigMenuTitle);
                Console.WriteLine();
                Console.WriteLine(string.Format(Text.ConfigItemInterval, config.ProbeIntervalSec));
                Console.WriteLine(string.Format(Text.ConfigItemRetryCount, config.RetryCount));
                Console.WriteLine(string.Format(Text.ConfigItemTimeout, config.ProbeTimeoutMs));
                Console.WriteLine(string.Format(Text.ConfigItemHost, config.ProbeHost));
                Console.WriteLine(string.Format(Text.ConfigItemRetryInterval, config.RetryIntervalSec));
                Console.WriteLine(string.Format(Text.ConfigItemLog, DescribeLog(config)));
                Console.WriteLine(string.Format(Text.ConfigItemLogMax, config.LogMaxLines));
                Console.WriteLine(Text.ConfigItemBack);
                Console.WriteLine();
                Console.Write("  请选择 > ");

                char key = Input.ReadKey();
                if (key == '0' || key == 27 || key == '\0') return;
                Console.WriteLine();

                bool changed = false;
                switch (key)
                {
                    case '1':
                        {
                            int value;
                            changed = EditInt(config, Text.NameProbeInterval, Constants.ProbeIntervalMin, Constants.ProbeIntervalMax, config.ProbeIntervalSec, out value);
                            if (changed) config.ProbeIntervalSec = value;
                            break;
                        }
                    case '2':
                        {
                            int value;
                            changed = EditInt(config, Text.NameRetryCount, Constants.RetryCountMin, Constants.RetryCountMax, config.RetryCount, out value);
                            if (changed) config.RetryCount = value;
                            break;
                        }
                    case '3':
                        {
                            int value;
                            changed = EditInt(config, Text.NameProbeTimeout, Constants.TimeoutMinMs, Constants.TimeoutMaxMs, config.ProbeTimeoutMs, out value);
                            if (changed) config.ProbeTimeoutMs = value;
                            break;
                        }
                    case '4':
                        changed = EditProbeHost(config);
                        break;
                    case '5':
                        {
                            int value;
                            changed = EditInt(config, Text.NameRetryInterval, Constants.RetryIntervalMin, Constants.RetryIntervalMax, config.RetryIntervalSec, out value);
                            if (changed) config.RetryIntervalSec = value;
                            break;
                        }
                    case '6':
                        changed = EditLog(config);
                        break;
                    case '7':
                        {
                            int value;
                            changed = EditInt(config, Text.NameLogMaxLines, Constants.LogMaxLinesMin, Constants.LogMaxLinesMax, config.LogMaxLines, out value);
                            if (changed) config.LogMaxLines = value;
                            break;
                        }
                    default:
                        break;
                }

                if (changed)
                {
                    config.Save(Paths.ConfigPath);

                    BeginPage(Text.ConfigEditTitle);
                    Console.WriteLine(Text.ConfigSaving);
                    Console.WriteLine();
                    if (!Shell.WakeDaemon() && config.Enabled)
                    {
                        Shell.StartDaemon();
                    }
                    Console.WriteLine(Text.ConfigSaved);
                    WaitBack("按任意键继续...");
                }
            }
        }

        private static string DescribeLog(Config config)
        {
            if (!config.LogEnabled) return Text.WordLogOff;
            LogLevel level = Logger.ParseLevel(config.LogLevelText);
            if (level == LogLevel.All) return Text.WordLogAll;
            if (level == LogLevel.Off) return Text.WordLogOff;
            return Text.WordLogProblem;
        }

        private static bool EditInt(Config config, string name, int min, int max, int current, out int value)
        {
            value = current;

            BeginPage(Text.ConfigEditTitle);
            Console.WriteLine("  项目：" + name);
            Console.WriteLine("  当前值：" + current + "    允许范围：" + min + " 至 " + max);
            Console.WriteLine("  直接回车保持当前值。");
            Console.WriteLine();

            string input = Input.ReadLine("  请输入新值：");
            if (string.IsNullOrEmpty(input))
            {
                Console.WriteLine();
                Console.WriteLine("  已保持原值 " + current + "。");
                WaitBack("按任意键返回...");
                return false;
            }
            int parsed;
            if (!int.TryParse(input, NumberStyles.Integer, CultureInfo.InvariantCulture, out parsed) || parsed < min || parsed > max)
            {
                Console.WriteLine();
                Console.WriteLine("  输入无效，取值范围为 " + min + " 至 " + max + " 的整数，本次未修改。");
                WaitBack("按任意键返回...");
                return false;
            }
            value = parsed;
            return true;
        }

        /// <summary>
        /// 在独立页面提示并读取一行文本输入。
        /// </summary>
        private static string ReadLineOnPage(string label, string current)
        {
            BeginPage(Text.ConfigEditTitle);
            Console.WriteLine("  项目：" + label);
            Console.WriteLine("  当前值：" + (string.IsNullOrEmpty(current) ? "（无）" : current));
            Console.WriteLine("  直接回车保持当前值。");
            Console.WriteLine();
            return Input.ReadLine("  请输入新值：");
        }

        private static bool EditProbeHost(Config config)
        {
            string input = ReadLineOnPage(Text.NameProbeHost, config.ProbeHost);
            if (string.IsNullOrEmpty(input))
            {
                Console.WriteLine();
                Console.WriteLine("  已保持原值 " + config.ProbeHost + "。");
                WaitBack("按任意键返回...");
                return false;
            }
            if (!IsValidHost(input))
            {
                Console.WriteLine();
                Console.WriteLine("  地址格式无效，请输入合法的 IPv4 地址或域名，本次未修改。");
                WaitBack("按任意键返回...");
                return false;
            }
            config.ProbeHost = input;
            return true;
        }

        /// <summary>
        /// 校验探测地址：IPv4 点分十进制或符合规则的域名。
        /// </summary>
        public static bool IsValidHost(string value)
        {
            if (string.IsNullOrEmpty(value) || value.Length > 253) return false;
            IPAddress address;
            if (IPAddress.TryParse(value, out address))
            {
                return address.AddressFamily == AddressFamily.InterNetwork;
            }
            return Regex.IsMatch(value, @"^(?=.{1,253}$)([a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,}$");
        }

        private static bool EditLog(Config config)
        {
            BeginPage(Text.ConfigEditTitle);
            Console.WriteLine(string.Format(Text.LogPromptFormat, DescribeLog(config)));
            Console.WriteLine();
            Console.WriteLine(Text.LogOptionOff);
            Console.WriteLine(Text.LogOptionProblem);
            Console.WriteLine(Text.LogOptionAll);
            Console.WriteLine();
            Console.Write("  请选择 > ");
            char key = Input.ReadKey();
            Console.WriteLine();
            if (key == '1')
            {
                config.LogEnabled = false;
                config.LogLevelText = "off";
                return true;
            }
            if (key == '2')
            {
                config.LogEnabled = true;
                config.LogLevelText = "problem";
                return true;
            }
            if (key == '3')
            {
                config.LogEnabled = true;
                config.LogLevelText = "all";
                return true;
            }
            Console.WriteLine("  输入无效，本次未修改。");
            WaitBack("按任意键返回...");
            return false;
        }

        /// <summary>
        /// 选项 4：诊断测试，输出网卡、探测与认证原始返回。
        /// </summary>
        private static void RunDiagnostics()
        {
            Config config = Config.Load(Paths.ConfigPath);
            if (config == null)
            {
                Console.WriteLine();
                Console.WriteLine("配置文件不存在，请先完成账号配置。");
                Input.Pause("按任意键返回主菜单...");
                return;
            }

            ConsoleHelper.Clear();
            Console.WriteLine(Text.Banner);
            Console.WriteLine();
            Console.WriteLine("  诊断测试");
            Console.WriteLine();

            Console.WriteLine("  本机网卡：");
            List<NicInfo> nics = Net.CandidateNics();
            if (nics.Count == 0) Console.WriteLine("    未发现可用网卡");
            foreach (NicInfo nic in nics)
            {
                Console.WriteLine("    " + nic.Ip + "    " + nic.Mac + "    " + nic.Name);
            }
            Console.WriteLine();

            bool macRandomized = Wlan.MacRandomizationEnabled();
            Console.WriteLine("  随机硬件地址：" + (macRandomized ? "已开启（建议关闭，可能导致认证掉线）" : "未开启或未检测到无线网卡"));
            if (macRandomized && !string.IsNullOrEmpty(Wlan.Detail))
            {
                Console.WriteLine("    检测依据：" + Wlan.Detail);
            }
            Console.WriteLine();

            PingOutcome probe = Net.Ping(config.ProbeHost, config.ProbeTimeoutMs, null);
            Console.WriteLine("  探测 " + config.ProbeHost + "：" + (probe.Ok ? "成功，耗时 " + probe.RttMs + " 毫秒" : "失败，" + probe.Detail));

            PingOutcome gateway = Net.Ping(config.Gateway, config.GatewayTimeoutMs, null);
            Console.WriteLine("  探测 " + config.Gateway + "：" + (gateway.Ok ? "成功，耗时 " + gateway.RttMs + " 毫秒" : "失败，" + gateway.Detail));

            NicInfo target = Net.FindGatewayNic(config.Gateway, config.GatewayTimeoutMs);
            if (target == null)
            {
                Console.WriteLine("  未找到可访问网关的网卡。");
            }
            else
            {
                Console.WriteLine("  将使用网卡：" + target.Ip + "    MAC " + target.Mac);
                Console.WriteLine();
                string answer = Input.ReadLine("  是否发送一次认证请求？[y/N]：");
                if (string.Equals(answer, "y", StringComparison.OrdinalIgnoreCase))
                {
                    AuthOutcome auth = Net.Login(config, target);
                    Console.WriteLine("  认证结果：" + (auth.Ok ? "成功" : "失败"));
                    Console.WriteLine("  原始返回：" + auth.Raw);
                }
            }

            Console.WriteLine();
            Input.Pause("按任意键返回主菜单...");
        }

        /// <summary>
        /// 清屏并输出页面标题。
        /// </summary>
        private static void BeginPage(string title)
        {
            ConsoleHelper.Clear();
            Console.WriteLine(title);
            Console.WriteLine();
        }

        private static void WaitBack(string prompt)
        {
            Console.WriteLine();
            Input.Pause(prompt);
        }

        /// <summary>
        /// 选项 5：注销校园网登录。
        /// </summary>
        private static void LogoutFromMenu()
        {
            BeginPage(Text.LogoutTitle);
            Config config = Config.Load(Paths.ConfigPath);
            if (config == null || string.IsNullOrEmpty(config.Account) || string.IsNullOrEmpty(config.Password))
            {
                Console.WriteLine("  " + Text.LogoutNeedsAccount);
                WaitBack("按任意键返回主菜单...");
                return;
            }

            Console.WriteLine(Text.LogoutStepConfirm);
            Console.WriteLine();
            string confirm = Input.ReadLine("  " + Text.LogoutConfirm);
            if (!string.Equals(confirm, "y", StringComparison.OrdinalIgnoreCase))
            {
                Console.WriteLine();
                Console.WriteLine("  已取消注销。");
                WaitBack("按任意键返回主菜单...");
                return;
            }

            if (Shell.MutexExists(Constants.MutexDaemon))
            {
                BeginPage(Text.LogoutTitle);
                Console.WriteLine(Text.LogoutStepConfirm);
                Console.WriteLine();
                Console.WriteLine("  [提示] " + Text.LogoutDaemonWarning);
                string answer = Input.ReadLine("  " + Text.LogoutDisableAutoPrompt);
                if (!string.Equals(answer, "n", StringComparison.OrdinalIgnoreCase))
                {
                    config.Enabled = false;
                    config.Save(Paths.ConfigPath);
                    Shell.WakeDaemon();
                    Logger.Warn("注销前已关闭自动登录");
                    Console.WriteLine();
                    Console.WriteLine(Text.AutoAuthOffDone);
                    WaitBack("按任意键继续...");
                }
            }

            BeginPage(Text.LogoutTitle);
            Console.WriteLine(Text.LogoutStepRunning);
            Console.WriteLine();

            NicInfo nic = Net.FindGatewayNic(config.Gateway, config.GatewayTimeoutMs);
            if (nic == null)
            {
                // 认证服务器不可达时回退使用运行状态中记录的网卡地址，保证注销请求仍可发出
                RuntimeState saved = RuntimeState.Load(Paths.StatePath);
                if (!string.IsNullOrEmpty(saved.NicIp) && !string.IsNullOrEmpty(saved.NicMac))
                {
                    nic = new NicInfo();
                    nic.Ip = saved.NicIp;
                    nic.Mac = saved.NicMac;
                    Console.WriteLine("  [提示] 认证服务器不可达，使用上次记录的网卡地址继续注销。");
                }
            }
            if (nic == null)
            {
                Console.WriteLine("  [x] " + Text.LogoutNicFailed);
                Logger.Warn("注销失败：未能确定可用网卡");
                WaitBack("按任意键返回主菜单...");
                return;
            }

            Console.WriteLine("  正在注销（网卡 " + nic.Ip + "，MAC " + nic.Mac + "）...");
            AuthOutcome outcome = Net.Logout(config, nic);

            RuntimeState state = RuntimeState.Load(Paths.StatePath);
            state.LastAuthTime = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture);
            state.LastAuthResult = outcome.Ok ? "已注销" : "注销失败";
            state.LastProbeOk = false;
            state.Save(Paths.StatePath);

            if (outcome.Ok)
            {
                Logger.Warn("已提交注销请求，服务端确认下线");
                Console.WriteLine("  " + Text.LogoutDone);
            }
            else
            {
                string preview = outcome.Raw.Replace("\r", " ").Replace("\n", " ");
                if (preview.Length > 200) preview = preview.Substring(0, 200) + "...";
                Logger.Warn("注销未成功：" + preview);
                Console.WriteLine("  " + string.Format(Text.LogoutFailedFormat, preview));
            }
            WaitBack("按任意键返回主菜单...");
        }

        /// <summary>
        /// 选项 6：开机自启动开关。
        /// </summary>
        private static void AutoStartMenu()
        {
            while (true)
            {
                string detail;
                bool valid = Installer.StartupShortcutValid(out detail);
                bool exists = File.Exists(Paths.ShortcutPath);

                BeginPage(Text.AutoStartTitle);
                Console.WriteLine("  当前状态：" + (valid ? "已开启" : (exists ? "快捷方式存在但配置异常" : "未开启")));
                Console.WriteLine("  位置：" + Paths.ShortcutPath);
                if (!valid && exists) Console.WriteLine("  [提示] " + detail);
                Console.WriteLine();
                Console.WriteLine("  [1] 开启开机自启动");
                Console.WriteLine("  [2] 关闭开机自启动");
                Console.WriteLine("  [0] 返回主菜单");
                Console.WriteLine();
                Console.Write("  请按数字键选择（按 Q 返回）> ");

                char key = Input.ReadKey();
                if (key == '1') { EnableAutoStart(); }
                else if (key == '2') { DisableAutoStart(); }
                else if (key == '0' || key == 'Q' || key == 'q' || key == 27 || key == '\r' || key == '\n') { return; }
            }
        }

        /// <summary>
        /// 创建启动目录快捷方式并回读校验。
        /// </summary>
        private static void EnableAutoStart()
        {
            BeginPage(Text.AutoStartTitle);
            Console.WriteLine("  正在创建开机自启动快捷方式...");
            Console.WriteLine();

            if (!File.Exists(Paths.InstalledExe))
            {
                Console.WriteLine("  [x] 未找到安装目录内的程序文件，请先完成安装。");
                WaitBack("按任意键返回...");
                return;
            }

            string reason;
            if (!Installer.CreateStartupShortcut(out reason))
            {
                Logger.Warn("开启开机自启动失败：" + reason);
                Console.WriteLine("  [x] 开启失败：" + reason);
                Console.WriteLine("      若提示权限不足，请以管理员身份运行后重试。");
                WaitBack("按任意键返回...");
                return;
            }

            Logger.Warn("已开启开机自启动");
            Console.WriteLine("  " + Text.AutoStartOnDone);
            Console.WriteLine("      启动项：" + Paths.ShortcutPath);
            WaitBack("按任意键返回...");
        }

        /// <summary>
        /// 删除启动目录快捷方式，已运行的守护进程保持不变。
        /// </summary>
        private static void DisableAutoStart()
        {
            BeginPage(Text.AutoStartTitle);
            Console.WriteLine("  正在删除开机自启动快捷方式...");
            Console.WriteLine();

            if (!File.Exists(Paths.ShortcutPath))
            {
                Console.WriteLine("  当前已是关闭状态。");
                WaitBack("按任意键返回...");
                return;
            }

            if (Installer.RemoveStartupShortcut())
            {
                Logger.Warn("已关闭开机自启动");
                Console.WriteLine("  " + Text.AutoStartOffDone);
            }
            else
            {
                Logger.Warn("关闭开机自启动失败：快捷方式删除失败");
                Console.WriteLine("  [x] " + Text.AutoStartRemoveFailed);
            }
            WaitBack("按任意键返回...");
        }

        /// <summary>
        /// 选项 0：卸载。要求二次确认，并删除配置。
        /// </summary>
        private static bool UninstallFromMenu()
        {
            BeginPage(Text.UninstallTitle);
            Console.WriteLine(Text.UninstallStepConfirm);
            Console.WriteLine();
            Console.WriteLine(string.Format(Text.UninstallScopeFormat, Paths.InstallDir));
            string confirm = Input.ReadLine("  请输入 y 确认卸载（其他任意输入取消）：");
            if (!string.Equals(confirm, "y", StringComparison.OrdinalIgnoreCase))
            {
                Console.WriteLine();
                Console.WriteLine("  已取消卸载。");
                WaitBack("按任意键返回主菜单...");
                return false;
            }

            BeginPage(Text.UninstallTitle);
            Console.WriteLine(Text.UninstallStepRunning);
            Console.WriteLine();

            bool runningInside = Paths.IsUnder(Paths.SelfExe, Paths.InstallDir);
            bool started;
            int exitCode = Installer.RunElevatedUninstall(Process.GetCurrentProcess().Id, out started);
            if (!started)
            {
                Console.WriteLine("  无法启动卸载程序（可能取消了管理员授权），卸载未执行。");
                WaitBack("按任意键返回主菜单...");
                return false;
            }
            if (exitCode != 0)
            {
                Console.WriteLine("  卸载失败，退出码 " + exitCode + "。");
                string failedResidue = Installer.CollectUninstallResidue();
                if (failedResidue.Length > 0) Console.WriteLine("  未清除的项：" + failedResidue);
                WaitBack("按任意键返回主菜单...");
                return false;
            }

            if (runningInside)
            {
                Console.WriteLine("  已卸载，本窗口关闭后将自动清理程序目录。");
                Thread.Sleep(800);
                return true;
            }

            bool removed = Installer.WaitDirectoryRemoved(Paths.InstallDir, Constants.DirectoryRemoveWaitMs);
            string residue = Installer.CollectUninstallResidue();
            if (removed && residue.Length == 0)
            {
                Console.WriteLine("  已卸载，程序目录、快捷方式与注册表信息已全部清除。");
            }
            else
            {
                Console.WriteLine("  卸载已执行，但仍有残留，请手动处理：" + residue);
            }
            WaitBack("按任意键退出...");
            return true;
        }
    }

    /// <summary>
    /// 程序入口与各运行模式的分发。
    /// </summary>
    internal static class Program
    {
        /// <summary>
        /// 程序入口与各运行模式的分发。
        /// </summary>
        [STAThread]
        private static int Main(string[] args)
        {
            try
            {
                Console.OutputEncoding = Encoding.UTF8;
                Console.InputEncoding = Encoding.UTF8;
                Console.Title = Constants.DisplayName;
            }
            catch { }

            string mode = args.Length > 0 ? args[0].ToLowerInvariant() : "";

            if (mode == Constants.ArgBoot) return Daemon.Run();
            if (mode == Constants.ArgInstallElevated) return RunInstallElevated();
            if (mode == Constants.ArgUninstallElevated) return RunUninstallElevated(args);
            if (mode == Constants.ArgRepairElevated) return RunRepairElevated();
            if (mode == Constants.ArgUpdateElevated) return RunUpdateElevated();
            if (mode == Constants.ArgUninstall) return RunUninstallInteractive();
            if (mode == Constants.ArgUninstallQuiet) return RunUninstallQuiet();
            if (mode == Constants.ArgInstalled)
            {
                if (args.Length > 1) Installer.SignalReady(args[1]);
                return RunInteractiveEntry();
            }
#if TESTBUILD
            if (mode == "-selftest") return SelfTest.Run();
#endif
            return RunInteractiveEntry();
        }

        /// <summary>
        /// 交互入口：区分安装版副本、已安装机器与首次运行。
        /// </summary>
        private static int RunInteractiveEntry()
        {
            try
            {
                bool installedCopy = Installer.IsInstalledCopy();
                bool installed = Installer.IsInstalled();

                if (!installedCopy)
                {
                    if (installed) return HandleReinstallOrLaunch();
                    return FirstRunInstall();
                }

                Console.WriteLine(Text.Banner);
                Console.WriteLine();

                string detail;
                if (!Installer.StartupShortcutValid(out detail))
                {
                    Console.WriteLine("[提示] " + detail + "。");
                    string answer = Input.ReadLine("是否立即修复开机自启？[Y/n]：");
                    if (!string.Equals(answer, "n", StringComparison.OrdinalIgnoreCase))
                    {
                        bool started;
                        int exitCode = Shell.RunElevatedSelf(Constants.ArgRepairElevated, 60000, out started);
                        if (started && exitCode == 0) Console.WriteLine("开机自启已修复。");
                        else Console.WriteLine("修复失败，请以管理员身份重新运行本程序后重试。");
                    }
                    Console.WriteLine();
                }

                Config config = Config.Load(Paths.ConfigPath);
                if (config == null || string.IsNullOrEmpty(config.Account) || string.IsNullOrEmpty(config.Password))
                {
                    Config created = config == null ? new Config() : config;
                    if (!Ui.PromptAccount(created, true)) return 0;
                    created.Save(Paths.ConfigPath);

                    if (created.Enabled && !Shell.MutexExists(Constants.MutexDaemon))
                    {
                        Shell.StartDaemon();
                    }
                    Console.WriteLine();
                    Console.WriteLine("配置已保存。");
                    Input.Pause("按任意键进入主菜单...");
                }

                return Ui.RunMenu();
            }
            catch (Exception ex)
            {
                Console.WriteLine("[x] 程序运行异常：" + ex.Message);
                Input.Pause("按任意键退出...");
                return 1;
            }
        }

        /// <summary>
        /// 已安装机器上运行非安装目录副本时的处理
        /// </summary>
        private static int HandleReinstallOrLaunch()
        {
            Console.WriteLine(Text.Banner);
            Console.WriteLine();

            string installedVersion = Installer.ReadInstalledVersion();
            Console.WriteLine(string.Format(Text.InstalledDetectedFormat, Paths.InstallDir,
                string.IsNullOrEmpty(installedVersion) ? "未知" : installedVersion));

            if (!Installer.IsNewerVersion(Constants.AppVersion, installedVersion))
            {
                Console.WriteLine();
                Console.WriteLine(Text.LaunchingInstalled);
                Shell.StartDetached(Paths.InstalledExe, "", false);
                return 0;
            }

            Console.WriteLine();
            Console.WriteLine(string.Format(Text.UpdateAvailableFormat, Constants.AppVersion, installedVersion));
            Console.WriteLine(Text.UpdateContentsNote);
            Console.WriteLine();
            string answer = Input.ReadLine(Text.UpdateConfirmPrompt);
            if (string.Equals(answer, "n", StringComparison.OrdinalIgnoreCase))
            {
                Console.WriteLine();
                Console.WriteLine(Text.UpdateCancelled);
                Console.WriteLine();
                Console.WriteLine(Text.LaunchingInstalled);
                Shell.StartDetached(Paths.InstalledExe, "", false);
                return 0;
            }

            Console.WriteLine();
            Console.WriteLine(Text.UpdateStarting);
            bool started;
            int exitCode = Shell.RunElevatedSelf(Constants.ArgUpdateElevated, 120000, out started);
            if (!started)
            {
                Console.WriteLine(Text.UpdateElevateFailed);
                Input.Pause("按任意键退出...");
                return 1;
            }
            if (exitCode != 0)
            {
                Console.WriteLine(string.Format(Text.UpdateFailedFormat, exitCode));
                Input.Pause("按任意键退出...");
                return 1;
            }

            Console.WriteLine(string.Format(Text.UpdateDoneFormat, Constants.AppVersion));

            // 更新后重新拉起后台守护
            Config updated = Config.Load(Paths.ConfigPath);
            if (updated != null && !string.IsNullOrEmpty(updated.Account))
            {
                if (!Shell.WakeDaemon() && !Shell.StartDaemon())
                {
                    Console.WriteLine(Text.UpdateDaemonRestartFailed);
                }
                else
                {
                    Console.WriteLine(Text.UpdateDaemonRestored);
                }
            }

            if (!Installer.LaunchInstalledWithHandshake())
            {
                Console.WriteLine(Text.InstallLaunchFailed);
                Input.Pause("按任意键退出...");
                return 1;
            }
            return 0;
        }

        /// <summary>
        /// 首次安装流程：确认、提权安装、启动安装版并退出。
        /// </summary>
        private static int FirstRunInstall()
        {
            Console.WriteLine(Text.Banner);
            Console.WriteLine();
            Console.WriteLine(Text.Intro);
            Console.WriteLine();
            Console.WriteLine(Text.InstallPrompt);

            char key = Input.ReadKey();
            if (key != '\r' && key != '\n') return 0;

            Console.WriteLine();
            Console.WriteLine("正在安装...");

            bool started;
            int exitCode = Shell.RunElevatedSelf(Constants.ArgInstallElevated, 120000, out started);
            if (!started)
            {
                Console.WriteLine("[x] 无法获取管理员权限，安装已取消。");
                Input.Pause("按任意键退出...");
                return 1;
            }
            if (exitCode != 0 || !Installer.IsInstalled())
            {
                Console.WriteLine("[x] 安装失败。");
                Console.WriteLine(Text.AntivirusHint);
                Input.Pause("按任意键退出...");
                return 1;
            }

            Console.WriteLine("[v] 已安装到 " + Paths.InstallDir);
            Console.WriteLine("[v] 已创建开机自启（" + Constants.ShortcutFile + " -boot）");
            Console.WriteLine("[v] 已注册开始菜单、桌面快捷方式与卸载信息");
            Console.WriteLine(Text.InstallLaunching);

            if (!Installer.LaunchInstalledWithHandshake())
            {
                Console.WriteLine(Text.InstallLaunchFailed);
                Console.WriteLine("正在回滚安装结果...");
                bool uninstallStarted;
                Shell.RunElevatedSelf(
                    Constants.ArgUninstallElevated + " " + Process.GetCurrentProcess().Id.ToString(CultureInfo.InvariantCulture),
                    60000,
                    out uninstallStarted);
                Installer.WaitDirectoryRemoved(Paths.InstallDir, Constants.DirectoryRemoveWaitMs);
                Console.WriteLine("[x] 已回滚，请检查杀毒软件拦截记录后重试。");
                Input.Pause("按任意键退出...");
                return 1;
            }

            return 0;
        }

        private static int RunInstallElevated()
        {
            Console.WriteLine("正在安装到 " + Paths.InstallDir + " ...");
            string error = Installer.Install();
            if (error != null)
            {
                Console.WriteLine("[x] 安装失败：" + error);
                Console.WriteLine(Text.AntivirusHint);
                return 1;
            }
            Console.WriteLine("[v] 程序文件已复制并通过校验");
            Console.WriteLine("[v] 安装标记与日志文件已生成");
            Console.WriteLine("[v] 开机自启快捷方式已创建");
            Console.WriteLine("[v] 开始菜单、桌面与卸载程序快捷方式已创建");
            Console.WriteLine("[v] 注册表卸载信息已写入：" + Registration.KeyFullPath);
            return 0;
        }

        /// <summary>
        /// 卸载程序入口
        /// </summary>
        private static int RunUninstallInteractive()
        {
            Console.WriteLine(Text.Banner);
            Console.WriteLine();
            Console.WriteLine(string.Format(Text.UninstallConfirmFormat, Paths.InstallDir));
            string confirm = Input.ReadLine("请输入 y 确认卸载（其他任意输入取消）：");
            if (!string.Equals(confirm, "y", StringComparison.OrdinalIgnoreCase))
            {
                Console.WriteLine("已取消卸载。");
                Input.Pause("按任意键退出...");
                return 0;
            }
            return ExecuteUninstall();
        }

        /// <summary>
        /// 静默卸载入口。
        /// </summary>
        private static int RunUninstallQuiet()
        {
            bool started;
            int exitCode = Installer.RunElevatedUninstall(Process.GetCurrentProcess().Id, out started);
            if (!started || exitCode != 0) return 1;
            return 0;
        }

        private static int ExecuteUninstall()
        {
            Console.WriteLine();
            Console.WriteLine("正在卸载...");
            bool runningInside = Paths.IsUnder(Paths.SelfExe, Paths.InstallDir);
            bool started;
            int exitCode = Installer.RunElevatedUninstall(Process.GetCurrentProcess().Id, out started);
            if (!started)
            {
                Console.WriteLine("[x] 无法启动卸载程序（可能取消了管理员授权），卸载未执行。");
                Input.Pause("按任意键退出...");
                return 1;
            }
            if (exitCode != 0)
            {
                Console.WriteLine("[x] 卸载失败，退出码 " + exitCode + "，请查看残留文件。");
                string failedResidue = Installer.CollectUninstallResidue();
                if (failedResidue.Length > 0) Console.WriteLine("未清除的项：" + failedResidue);
                Input.Pause("按任意键退出...");
                return 1;
            }

            if (runningInside)
            {
                Console.WriteLine("[v] 已卸载，本窗口关闭后将自动清理程序目录。");
                Thread.Sleep(800);
                return 0;
            }

            bool removed = Installer.WaitDirectoryRemoved(Paths.InstallDir, Constants.DirectoryRemoveWaitMs);
            string residue = Installer.CollectUninstallResidue();
            if (removed && residue.Length == 0)
            {
                Console.WriteLine("[v] 已卸载，程序目录、快捷方式与注册表信息已全部清除。");
            }
            else
            {
                Console.WriteLine("[!] 卸载已执行，但仍有残留，请手动处理：" + residue);
            }
            Input.Pause("按任意键退出...");
            return 0;
        }

        /// <summary>
        /// 提权卸载子流程。
        /// </summary>
        private static int RunUninstallElevated(string[] args)
        {
            int protectedProcessId = 0;
            if (args.Length > 1)
            {
                int.TryParse(args[1], NumberStyles.Integer, CultureInfo.InvariantCulture, out protectedProcessId);
            }

            Console.WriteLine("正在卸载...");
            string error = Installer.Uninstall(protectedProcessId);
            if (error != null)
            {
                Console.WriteLine("[x] 卸载失败：" + error);
                return 1;
            }
            Console.WriteLine(Text.UninstallElevatedDone);
            return 0;
        }

        /// <summary>
        /// 提权更新子流程
        /// </summary>
        private static int RunUpdateElevated()
        {
            Console.WriteLine("正在更新到版本 " + Constants.AppVersion + " ...");
            string error = Installer.Update();
            if (error != null)
            {
                Console.WriteLine("[x] 更新失败：" + error);
                return 1;
            }
            Console.WriteLine("[v] 程序文件已替换并通过校验");
            Console.WriteLine("[v] 安装标记与注册表版本已更新");
            Console.WriteLine("[v] 账号配置、运行状态与日志保持不变");
            return 0;
        }

        private static int RunRepairElevated()
        {
            string error = Installer.Repair();
            if (error != null)
            {
                Console.WriteLine("[x] 修复失败：" + error);
                return 1;
            }
            Console.WriteLine("[v] 开机自启已修复");
            return 0;
        }
    }

#if TESTBUILD
    /// <summary>
    /// 测试构建专用自检。
    /// </summary>
    internal static class SelfTest
    {
        private static int _failures;

        public static int Run()
        {
            _failures = 0;
            Console.WriteLine("== 自检开始 ==");

            TestConfigRoundTrip();
            TestMacRandomization();
            TestLogLevels();
            TestLogRotation();
            TestLogMaxLines();
            TestHashAndVerify();
            TestShortcut();
            TestTray();
            TestAutoStart();
            TestLogout();
            TestVersionUpdate();
            TestProcessWatchdog();
            TestNotifySilence();
            TestIsp();
            TestPing();
            TestInstallAndUninstall();

            Console.WriteLine("== 自检结束，失败 " + _failures + " 项 ==");
            return _failures == 0 ? 0 : 1;
        }

        private static void Check(string name, bool condition)
        {
            Console.WriteLine((condition ? "[PASS] " : "[FAIL] ") + name);
            if (!condition) _failures++;
        }

        private static void TestMacRandomization()
        {
            string disabledEnglish = "    Auto configuration logic is enabled on interface \"WLAN\"\r\n    MAC randomization disabled on interface WLAN\r\n";
            string enabledEnglish = "    MAC randomization enabled on interface WLAN\r\n";
            string enabledChinese = "    MAC 随机化已在接口 WLAN 上启用\r\n";
            string disabledChinese = "    MAC 随机化已在接口 WLAN 上禁用\r\n";
            string noWireless = "There is no wireless interface on the system.\r\n";

            string detail;
            Check("MAC随机化-英文已禁用不告警", !Wlan.ParseMacRandomization(disabledEnglish, out detail));
            Check("MAC随机化-英文已启用告警", Wlan.ParseMacRandomization(enabledEnglish, out detail));
            Check("MAC随机化-中文已启用告警", Wlan.ParseMacRandomization(enabledChinese, out detail));
            Check("MAC随机化-中文已禁用不告警", !Wlan.ParseMacRandomization(disabledChinese, out detail));
            Check("MAC随机化-无无线网卡不告警", !Wlan.ParseMacRandomization(noWireless, out detail));

            Console.WriteLine("  [信息] 本机随机硬件地址状态：" + (Wlan.MacRandomizationEnabled() ? "已开启" : "未开启或未检测到"));
        }

        private static void TestConfigRoundTrip()
        {
            string path = Path.Combine(Paths.InstallDir, "test-config.json");
            Directory.CreateDirectory(Paths.InstallDir);
            Config config = new Config();
            config.Account = "20230001";
            config.Password = "P@ss word\"quote";
            config.ProbeIntervalSec = 15;
            config.RetryCount = 2;
            config.LogLevelText = "all";
            config.Save(path);

            Config loaded = Config.Load(path);
            Check("配置读写-账号", loaded != null && loaded.Account == "20230001");
            Check("配置读写-密码含特殊字符", loaded != null && loaded.Password == "P@ss word\"quote");
            Check("配置读写-整数项", loaded != null && loaded.ProbeIntervalSec == 15 && loaded.RetryCount == 2);
            Check("配置读写-日志级别", loaded != null && loaded.LogLevelText == "all");
            Check("配置校验-合法IPv4", Ui.IsValidHost("223.6.6.6"));
            Check("配置校验-合法域名", Ui.IsValidHost("www.baidu.com"));
            Check("配置校验-非法地址", !Ui.IsValidHost("999.1.1.1") && !Ui.IsValidHost("abc"));
        }

        private static void TestLogLevels()
        {
            Config config = new Config();
            config.LogEnabled = false;
            config.LogLevelText = "off";
            Logger.Configure(config.LogEnabled, config.LogLevelText);
            Logger.Warn("关闭级别不应写入");
            Check("日志级别-关闭不写入", !File.Exists(Paths.LogPath) || File.ReadAllText(Paths.LogPath).IndexOf("关闭级别不应写入", StringComparison.Ordinal) < 0);

            config.LogEnabled = true;
            config.LogLevelText = "problem";
            Logger.Configure(config.LogEnabled, config.LogLevelText);
            Logger.Info("仅问题级别不应写入成功日志");
            Logger.Warn("仅问题级别应写入告警");
            string text = File.Exists(Paths.LogPath) ? File.ReadAllText(Paths.LogPath) : "";
            Check("日志级别-仅问题写入告警", text.IndexOf("仅问题级别应写入告警", StringComparison.Ordinal) >= 0);
            Check("日志级别-仅问题过滤信息", text.IndexOf("仅问题级别不应写入成功日志", StringComparison.Ordinal) < 0);

            config.LogLevelText = "all";
            Logger.Configure(config.LogEnabled, config.LogLevelText);
            Logger.Info("全部级别应写入信息");
            text = File.ReadAllText(Paths.LogPath);
            Check("日志级别-全部写入信息", text.IndexOf("全部级别应写入信息", StringComparison.Ordinal) >= 0);
        }

        private static void TestLogRotation()
        {
            Logger.Configure(true, "all");
            for (int i = 0; i < Constants.LogMaxLines + 120; i++)
            {
                Logger.Info("滚动测试行 " + i.ToString(CultureInfo.InvariantCulture));
            }
            string[] lines = File.ReadAllLines(Paths.LogPath);
            Check("日志滚动-行数不超过上限", lines.Length <= Constants.LogMaxLines);
            Check("日志滚动-保留最新内容", lines[lines.Length - 1].IndexOf("滚动测试行 419", StringComparison.Ordinal) >= 0);
        }

        private static void TestLogMaxLines()
        {
            string path = Path.Combine(Paths.InstallDir, "test-logmax-config.json");
            Directory.CreateDirectory(Paths.InstallDir);
            Config config = new Config();
            config.LogMaxLines = 120;
            config.Save(path);
            Config loaded = Config.Load(path);
            Check("日志上限-配置读写往返", loaded != null && loaded.LogMaxLines == 120);
            try { File.Delete(path); }
            catch { }

            Logger.Configure(true, "all", 120);
            for (int i = 0; i < 200; i++)
            {
                Logger.Info("上限测试行 " + i.ToString(CultureInfo.InvariantCulture));
            }
            string[] lines = File.ReadAllLines(Paths.LogPath);
            Check("日志上限-按配置值滚动", lines.Length <= 120);
            Check("日志上限-保留最新内容", lines[lines.Length - 1].IndexOf("上限测试行 199", StringComparison.Ordinal) >= 0);

            // 恢复默认上限，避免影响后续用例
            Logger.Configure(true, "all", Constants.LogMaxLines);
        }

        private static void TestHashAndVerify()
        {
            string source = Path.Combine(Paths.InstallDir, "hash-source.bin");
            File.WriteAllText(source, "guishi-net-test-content");
            string hash = Shell.Sha256(source);
            Check("摘要计算-长度64", hash.Length == 64);
            Check("摘要计算-稳定", string.Equals(hash, Shell.Sha256(source), StringComparison.Ordinal));
        }

        private static void TestShortcut()
        {
            Directory.CreateDirectory(Paths.StartupDir);
            string lnk = Path.Combine(Paths.StartupDir, Constants.ShortcutFile);
            bool created = Shortcut.Create(lnk, Paths.SelfExe, Constants.ArgBoot, Paths.InstallDir, Paths.SelfExe, "测试");
            Check("快捷方式-创建", created);
            string target;
            string arguments;
            bool read = Shortcut.Read(lnk, out target, out arguments);
            Check("快捷方式-读取目标", read && Paths.SamePath(target, Paths.SelfExe));
            Check("快捷方式-读取参数", read && arguments.IndexOf(Constants.ArgBoot, StringComparison.OrdinalIgnoreCase) >= 0);
            Check("快捷方式-删除", Shortcut.Delete(lnk) && !File.Exists(lnk));
        }

        private static void TestTray()
        {
            Icon icon = TrayIcon.LoadIcon();
            Check("托盘-图标取自程序文件", icon != null && icon.Width > 0 && !object.ReferenceEquals(icon, SystemIcons.Application));

            using (ContextMenuStrip menu = TrayIcon.BuildMenu())
            {
                Check("托盘-菜单项齐全", menu != null && menu.Items.Count == 9);
            }
            icon.Dispose();
        }

        private static void TestLogout()
        {
            Config config = new Config();
            config.Account = "20230001";
            config.Password = "P@ss";
            NicInfo nic = new NicInfo();
            nic.Ip = "10.155.1.20";
            nic.Mac = "64bc58858a5e";

            string logoutUrl = Net.BuildLogoutUrl(config, nic);
            Check("注销地址-使用 logout 路径", logoutUrl.IndexOf("/eportal/portal/logout", StringComparison.Ordinal) >= 0);
            Check("注销地址-独立 callback", logoutUrl.IndexOf("callback=dr1002", StringComparison.Ordinal) >= 0);
            Check("注销地址-含注销专有参数",
                logoutUrl.IndexOf("ac_logout=0", StringComparison.Ordinal) >= 0
                && logoutUrl.IndexOf("register_mode=0", StringComparison.Ordinal) >= 0
                && logoutUrl.IndexOf("wlan_vlan_id=1", StringComparison.Ordinal) >= 0);
            Check("注销地址-网卡与语言标识",
                logoutUrl.IndexOf("wlan_user_ip=10.155.1.20", StringComparison.Ordinal) >= 0
                && logoutUrl.IndexOf("wlan_user_mac=64bc58858a5e", StringComparison.Ordinal) >= 0
                && logoutUrl.EndsWith("&lang=zh", StringComparison.Ordinal));
            Check("注销地址-参数位置符合参考", logoutUrl.IndexOf("user_password=P%40ss&ac_logout=0&register_mode=0&wlan_user_ip=", StringComparison.Ordinal) >= 0);

            string loginUrl = Net.BuildLoginUrl(config, nic);
            Check("登录地址不受注销改动影响",
                loginUrl.IndexOf("/portal/login", StringComparison.Ordinal) >= 0
                && loginUrl.IndexOf("callback=dr1003", StringComparison.Ordinal) >= 0
                && loginUrl.IndexOf("ac_logout", StringComparison.Ordinal) < 0);

            Check("注销判定-result为1", Net.IsLogoutSuccess("{\"result\":1,\"msg\":null}"));
            Check("注销判定-未登录视为完成", Net.IsLogoutSuccess("{\"result\":5,\"msg\":\"user not login\"}"));
            Check("注销判定-失败返回不误判", !Net.IsLogoutSuccess("{\"result\":3,\"msg\":\"error\"}"));

            string path = Path.Combine(Paths.InstallDir, "test-logout-config.json");
            Directory.CreateDirectory(Paths.InstallDir);
            config.LogoutCallback = "dr9999";
            config.VlanId = 100;
            config.Save(path);
            Config reloaded = Config.Load(path);
            Check("注销参数-配置读写往返",
                reloaded != null && reloaded.LogoutCallback == "dr9999" && reloaded.VlanId == 100
                && reloaded.AcLogout == 0 && reloaded.RegisterMode == 0);
            try { File.Delete(path); }
            catch { }
        }

        private static void TestAutoStart()
        {
            string reason;
            Check("自启开关-开启生效", Installer.CreateStartupShortcut(out reason) && File.Exists(Paths.ShortcutPath));
            Check("自启开关-状态可判定", Installer.StartupShortcutValid(out reason));
            Check("自启开关-关闭生效", Installer.RemoveStartupShortcut() && !File.Exists(Paths.ShortcutPath));
        }

        /// <summary>
        /// 验证外部进程写满 stderr 后挂起时，Shell.Run 仍按超时返回而不是等子进程自然结束。
        /// </summary>
        private static void TestProcessWatchdog()
        {
            string output;
            int exitCode;
            DateTime start = DateTime.Now;
            bool ok = Shell.Run("powershell.exe",
                "-NoProfile -Command \"1..4000 | %{ [Console]::Error.WriteLine('xxxxxxxx'); }; Start-Sleep -Seconds 25\"",
                3000, out output, out exitCode);
            int elapsedMs = (int)(DateTime.Now - start).TotalMilliseconds;
            Console.WriteLine("  [信息] 挂起子进程用例耗时 " + elapsedMs.ToString(CultureInfo.InvariantCulture) + " 毫秒（超时设定 3000，子进程自身挂 25000）");
            Check("外部进程-挂起子进程按超时判定失败", !ok);
            Check("外部进程-超时后未等子进程自然结束", elapsedMs < 12000);
        }

        private static void TestVersionUpdate()
        {
            Check("版本比较-1.1.0 比 1.0.0 新", Installer.IsNewerVersion("1.1.0", "1.0.0"));
            Check("版本比较-修订号参与比较", Installer.IsNewerVersion("1.10.0", "1.9.9"));
            Check("版本比较-相同版本不算更新", !Installer.IsNewerVersion("1.1.0", "1.1.0"));
            Check("版本比较-旧副本不算更新", !Installer.IsNewerVersion("1.0.0", "1.1.0"));
            Check("版本比较-无法解析时不更新", !Installer.IsNewerVersion("abc", "1.0.0") && !Installer.IsNewerVersion("1.1.0", null));
            Check("版本比较-无标记时不更新", !Installer.IsNewerVersion(Constants.AppVersion, null));

            Directory.CreateDirectory(Paths.InstallDir);
            Config seed = new Config();
            seed.Account = "20230001";
            seed.Password = "pwd";
            seed.Save(Paths.ConfigPath);

            string installReason = Installer.Install();
            Check("更新-前置安装成功", installReason == null);

            string marker = File.ReadAllText(Paths.MarkerPath, Encoding.UTF8)
                .Replace("version=" + Constants.AppVersion, "version=1.0.0");
            File.WriteAllText(Paths.MarkerPath, marker, new UTF8Encoding(true));
            Check("更新-标记读回旧版本", Installer.ReadInstalledVersion() == "1.0.0");
            Check("更新-当前副本判定为更新", Installer.IsNewerVersion(Constants.AppVersion, Installer.ReadInstalledVersion()));

            string updateError = Installer.Update();
            Check("更新-就地更新未报错", updateError == null);
            Check("更新-标记版本已刷新", Installer.ReadInstalledVersion() == Constants.AppVersion);
            Config kept = Config.Load(Paths.ConfigPath);
            Check("更新-账号配置保留", kept != null && kept.Account == "20230001" && kept.Password == "pwd");
            Check("更新-程序文件存在", File.Exists(Paths.InstalledExe));

            bool daemonStarted = Shell.StartDaemon();
            bool daemonAlive = false;
            for (int i = 0; i < 15 && !daemonAlive; i++)
            {
                Thread.Sleep(200);
                daemonAlive = Shell.MutexExists(Constants.MutexDaemon);
            }
            Check("更新-后台守护可重新拉起并保持运行", daemonStarted && daemonAlive);
            Shell.KillProcessesInDir(Paths.InstallDir, 0);
            Thread.Sleep(300);

            try { File.Delete(Paths.ConfigPath); }
            catch { }
        }

        private static void TestNotifySilence()
        {
            Check("通知-整轮失败后首次推送", Daemon.ShouldNotify(false, false, false));
            Check("通知-静默期失败不再推送", !Daemon.ShouldNotify(false, true, false));
            Check("通知-手动触发不受静默限制", Daemon.ShouldNotify(false, true, true));
            Check("通知-成功结果不被静默抑制", Daemon.ShouldNotify(true, true, false));
            Check("重试-一轮内连续无间隔", new Config().AuthRetryDelayMs == 0);
            Check("重试-一轮尝试次数等于 retry_count", Daemon.AttemptsFor(new Config()) == 3);
            Check("重试-配置为 0 时至少尝试一次", Daemon.AttemptsFor(new Config { RetryCount = 0 }) == 1);
            Check("超时-认证请求跟随探测超时配置", Net.RequestTimeoutMs(new Config()) == 3000);
            Check("超时-配置非法时回退默认值", Net.RequestTimeoutMs(new Config { ProbeTimeoutMs = 999999 }) == Constants.HttpTimeoutMs);
            Check("文案-开关名称已改为自动登录",
                Text.TrayToggleOn == "开启自动登录"
                && Text.TrayToggleOff == "关闭自动登录"
                && Text.TrayStatusEnabled.IndexOf("自动登录") >= 0
                && Text.MenuStatusFormat.IndexOf("自动登录") >= 0
                && Text.MenuItemToggle.IndexOf("自动认证") < 0
                && Text.AutoAuthStopped.IndexOf("自动认证") < 0);

            bool noThrow = true;
            try { Shell.KillProcessesInDir(Paths.InstallDir, 0); }
            catch { noThrow = false; }
            Check("退出-关闭窗口进程调用不抛异常", noThrow);

            Check("恢复通知-手动触发立即反馈", Daemon.ShouldNotifyRecovery(true, false, false));
            Check("恢复通知-正常态重复成功不推送", !Daemon.ShouldNotifyRecovery(false, false, true));
            Check("恢复通知-静默态且探测确认时推送", Daemon.ShouldNotifyRecovery(false, true, true));
            Check("恢复通知-认证抖动序列仅弹两条", SimulateFlapping(false) == 2);
            Check("恢复通知-旧规则同一序列弹四条且含误报", SimulateFlapping(true) == 4);
        }

        /// <summary>
        /// 复现实测到的认证与连通性抖动序列
        /// </summary>
        private static int SimulateFlapping(bool legacy)
        {
            bool quiet = false;
            bool pending = false;
            int notifications = 0;

            bool[] probeOk = new bool[] { false, false, false, true, false, true, false, true };
            bool[] authOk = new bool[] { false, false, true, true, true, true, true, true };

            for (int i = 0; i < probeOk.Length; i++)
            {
                if (probeOk[i])
                {
                    if (legacy)
                    {
                        if (quiet)
                        {
                            quiet = false;
                            notifications++;
                        }
                        continue;
                    }
                    if (pending && Daemon.ShouldNotifyRecovery(false, quiet, true))
                    {
                        pending = false;
                        quiet = false;
                        notifications++;
                    }
                    continue;
                }

                if (authOk[i])
                {
                    if (legacy)
                    {
                        quiet = false;
                        notifications++;
                        continue;
                    }
                    if (quiet && !pending) pending = true;
                    continue;
                }

                if (!Daemon.ShouldNotify(false, quiet, false)) continue;
                quiet = true;
                notifications++;
            }
            return notifications;
        }

        private static void TestIsp()
        {
            Check("运营商-后缀映射与参考脚本一致",
                Isp.Suffix(0).Length == 0
                && Isp.Suffix(1) == "@cmcc"
                && Isp.Suffix(2) == "@telecom"
                && Isp.Suffix(3) == "@unicom"
                && Isp.Suffix(4) == "@sarft");
            Check("运营商-名称映射", Isp.Name(0) == "校园网" && Isp.Name(2) == "电信");
            Check("运营商-反查序号",
                Isp.IndexOfSuffix("") == Isp.Campus
                && Isp.IndexOfSuffix("@Telecom") == 2
                && Isp.IndexOfSuffix("  @cmcc  ") == 1);
            Check("运营商-不在列表的后缀按校园网", Isp.IndexOfSuffix("@other") == Isp.Campus);
            Check("运营商-越界序号按校园网", !Isp.IsValidIndex(5) && Isp.Suffix(9).Length == 0);

            Config config = new Config();
            config.Account = "20230001";
            config.Password = "pwd";
            config.AccountSuffix = Isp.Suffix(2);
            NicInfo nic = new NicInfo();
            nic.Ip = "10.155.1.20";
            nic.Mac = "64bc58858a5e";
            string url = Net.BuildLoginUrl(config, nic);
            Check("运营商-登录地址含编码后缀", url.IndexOf("user_account=20230001%40telecom&", StringComparison.Ordinal) >= 0);
        }

        private static void TestPing()
        {
            PingOutcome local = Net.Ping("127.0.0.1", 3000, null);
            Check("探测-回环地址成功", local.Ok);

            PingOutcome unreachable = Net.Ping("192.0.2.1", 1000, null);
            Check("探测-保留地址超时", !unreachable.Ok);

            List<NicInfo> nics = Net.CandidateNics();
            Console.WriteLine("  [信息] 检测到 " + nics.Count + " 个 IPv4 地址");
            foreach (NicInfo nic in nics)
            {
                Console.WriteLine("         " + nic.Ip + " " + nic.Mac + " " + nic.Name);
            }
        }

        private static void TestInstallAndUninstall()
        {
            if (Directory.Exists(Paths.InstallDir)) Directory.Delete(Paths.InstallDir, true);
            if (Directory.Exists(Paths.StartupDir)) Directory.Delete(Paths.StartupDir, true);
            if (Directory.Exists(Paths.StartMenuDir)) Directory.Delete(Paths.StartMenuDir, true);
            if (Directory.Exists(Paths.DesktopDir)) Directory.Delete(Paths.DesktopDir, true);

            string error = Installer.Install();
            if (error != null) Console.WriteLine("  [信息] 安装失败原因：" + error);
            Check("安装-执行成功", error == null);
            Check("安装-程序文件存在", File.Exists(Paths.InstalledExe));
            Check("安装-安装标记存在", File.Exists(Paths.MarkerPath));
            Check("安装-日志文件存在", File.Exists(Paths.LogPath));
            string shortcutDetail;
            Check("安装-自启快捷方式有效", Installer.StartupShortcutValid(out shortcutDetail));

            try
            {
                Directory.CreateDirectory(Paths.LegacyStartMenuDir);
                File.WriteAllText(Paths.LegacyStartMenuShortcutPath, "legacy");
                File.WriteAllText(Paths.LegacyDesktopShortcutPath, "legacy");
            }
            catch { }
            string shellDetail;
            Check("安装-开始菜单与桌面快捷方式有效", Installer.ShellShortcutsValid(out shellDetail));
            Check("安装-卸载程序快捷方式存在", File.Exists(Paths.UninstallShortcutPath));
            Check("安装-注册表卸载信息已登记", Registration.Exists());
            string uninstallString;
            Check("安装-注册表卸载命令指向安装目录", Registration.TryReadUninstallString(out uninstallString)
                && uninstallString.IndexOf(Paths.InstalledExe, StringComparison.OrdinalIgnoreCase) >= 0
                && uninstallString.IndexOf(Constants.ArgUninstall, StringComparison.OrdinalIgnoreCase) >= 0);

            string uninstallError = Installer.Uninstall(0);
            bool removed = Installer.WaitDirectoryRemoved(Paths.InstallDir, Constants.DirectoryRemoveWaitMs);
            Check("卸载-执行成功", uninstallError == null);
            Check("卸载-目录已删除", removed);
            Check("卸载-快捷方式已删除", !File.Exists(Path.Combine(Paths.StartupDir, Constants.ShortcutFile)));
            Check("卸载-开始菜单与桌面快捷方式已删除",
                !File.Exists(Paths.StartMenuShortcutPath) && !File.Exists(Paths.UninstallShortcutPath) && !File.Exists(Paths.DesktopShortcutPath));
            Check("卸载-旧名称快捷方式已清理",
                !File.Exists(Paths.LegacyStartMenuShortcutPath) && !File.Exists(Paths.LegacyDesktopShortcutPath));
            Check("卸载-注册表卸载信息已删除", !Registration.Exists());
            Check("卸载-无残留项", Installer.CollectUninstallResidue().Length == 0);
        }
    }
#endif
}
