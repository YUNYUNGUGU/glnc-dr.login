use std::fs;

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};

use crate::paths;
use crate::text;
use crate::winutil::{now_date_compact, pcwstr, reg_query_string, to_wide};

const UNINSTALL_ROOT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\";
const KEY_NAME: &str = "GuishiNetLogin";

/// 返回卸载注册表项的完整路径，供日志与残留提示使用。
pub fn key_full_path() -> String {
    format!(r"HKEY_LOCAL_MACHINE\{}{}", UNINSTALL_ROOT, KEY_NAME)
}

fn full_subkey() -> String {
    format!("{}{}", UNINSTALL_ROOT, KEY_NAME)
}

/// 写入 REG_SZ 值。
///
/// # Safety
/// `key` 必须为已打开的 HKEY。
unsafe fn set_sz(key: HKEY, name: &str, value: &str) -> Result<(), String> {
    let name_w = to_wide(name);
    let value_w = to_wide(value);
    let bytes = std::slice::from_raw_parts(value_w.as_ptr() as *const u8, value_w.len() * 2);
    let res = RegSetValueExW(key, pcwstr(&name_w), None, REG_SZ, Some(bytes));
    if res != ERROR_SUCCESS {
        return Err(format!("写入注册表值 {} 失败", name));
    }
    Ok(())
}

/// 写入 REG_DWORD 值。
///
/// # Safety
/// `key` 必须为已打开的 HKEY。
unsafe fn set_dword(key: HKEY, name: &str, value: u32) -> Result<(), String> {
    let name_w = to_wide(name);
    let bytes = value.to_le_bytes();
    let res = RegSetValueExW(key, pcwstr(&name_w), None, REG_DWORD, Some(&bytes));
    if res != ERROR_SUCCESS {
        return Err(format!("写入注册表值 {} 失败", name));
    }
    Ok(())
}

/// 写入卸载项并回读校验卸载命令指向安装目录内的程序。
pub fn write() -> Result<(), String> {
    unsafe {
        let subkey = to_wide(&full_subkey());
        let mut key = HKEY::default();
        let res = RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            pcwstr(&subkey),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_WRITE,
            None,
            &mut key,
            None,
        );
        if res != ERROR_SUCCESS {
            return Err("无法创建注册表卸载项".to_string());
        }

        let exe = paths::installed_exe().to_string_lossy().to_string();
        let size = fs::metadata(paths::installed_exe())
            .map(|m| m.len())
            .unwrap_or(0);

        let result = (|| -> Result<(), String> {
            set_sz(key, "DisplayName", paths::DISPLAY_NAME)?;
            set_sz(key, "DisplayVersion", paths::APP_VERSION)?;
            set_sz(key, "Publisher", paths::PUBLISHER)?;
            set_sz(key, "DisplayIcon", &format!("{},0", exe))?;
            set_sz(key, "InstallLocation", &paths::install_dir().to_string_lossy())?;
            set_sz(key, "InstallDate", &now_date_compact())?;
            set_sz(key, "UninstallString", &format!("\"{}\" {}", exe, paths::ARG_UNINSTALL))?;
            set_sz(
                key,
                "QuietUninstallString",
                &format!("\"{}\" {}", exe, paths::ARG_UNINSTALL_QUIET),
            )?;
            set_sz(key, "Comments", text::MENU_SHORTCUT_DESCRIPTION)?;
            set_dword(key, "NoModify", 1)?;
            set_dword(key, "NoRepair", 1)?;
            set_dword(key, "SystemComponent", 0)?;
            set_dword(key, "EstimatedSize", (size / 1024) as u32)?;
            Ok(())
        })();
        let _ = RegCloseKey(key);
        result?;

        let uninstall_string = match try_read_uninstall_string() {
            Some(s) => s,
            None => return Err("注册表卸载项写入后校验失败".to_string()),
        };
        let exe_lower = exe.to_lowercase();
        let us_lower = uninstall_string.to_lowercase();
        if !us_lower.contains(&exe_lower) || !us_lower.contains(paths::ARG_UNINSTALL) {
            return Err("注册表卸载命令未指向安装目录内的卸载程序".to_string());
        }
        Ok(())
    }
}

/// 卸载项是否存在。
pub fn exists() -> bool {
    unsafe {
        let subkey = to_wide(&full_subkey());
        let mut key = HKEY::default();
        let res = RegOpenKeyExW(HKEY_LOCAL_MACHINE, pcwstr(&subkey), Some(0), KEY_READ, &mut key);
        if res == ERROR_SUCCESS {
            let _ = RegCloseKey(key);
            true
        } else {
            false
        }
    }
}

/// 读取卸载项中的 `UninstallString`。
pub fn try_read_uninstall_string() -> Option<String> {
    unsafe {
        let subkey = to_wide(&full_subkey());
        let mut key = HKEY::default();
        let res = RegOpenKeyExW(HKEY_LOCAL_MACHINE, pcwstr(&subkey), Some(0), KEY_READ, &mut key);
        if res != ERROR_SUCCESS {
            return None;
        }
        let value = reg_query_string(key, "UninstallString");
        let _ = RegCloseKey(key);
        match value {
            Some(v) if !v.is_empty() => Some(v),
            _ => None,
        }
    }
}

/// 删除卸载项并回读确认；不存在视为成功。
pub fn remove() -> Result<(), String> {
    unsafe {
        if !exists() {
            return Ok(());
        }
        let subkey = to_wide(&full_subkey());
        let res = RegDeleteTreeW(HKEY_LOCAL_MACHINE, pcwstr(&subkey));
        if res != ERROR_SUCCESS {
            return Err(format!("删除注册表卸载项失败：错误码 {}", res.0));
        }
        if exists() {
            return Err("注册表卸载项删除失败".to_string());
        }
        Ok(())
    }
}
