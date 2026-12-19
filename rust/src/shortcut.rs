use std::path::Path;

use windows::core::Interface;
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

use crate::winutil::{from_wide, pcwstr, to_wide};

/// 创建快捷方式文件；成功返回文件存在。
pub fn create(
    path: &Path,
    target: &str,
    arguments: &str,
    working_directory: &str,
    icon_path: &str,
    description: &str,
) -> bool {
    unsafe {
        let link: IShellLinkW = match CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) {
            Ok(l) => l,
            Err(_) => return false,
        };

        let target_w = to_wide(target);
        if link.SetPath(pcwstr(&target_w)).is_err() {
            return false;
        }
        let args_w = to_wide(arguments);
        let _ = link.SetArguments(pcwstr(&args_w));
        let wd_w = to_wide(working_directory);
        let _ = link.SetWorkingDirectory(pcwstr(&wd_w));
        let icon_w = to_wide(icon_path);
        let _ = link.SetIconLocation(pcwstr(&icon_w), 0);
        let desc_w = to_wide(description);
        let _ = link.SetDescription(pcwstr(&desc_w));

        let file: IPersistFile = match link.cast() {
            Ok(f) => f,
            Err(_) => return false,
        };
        let path_w = to_wide(&path.to_string_lossy());
        if file.Save(pcwstr(&path_w), true).is_err() {
            return false;
        }
        path.exists()
    }
}

/// 读取快捷方式的目标与参数；文件缺失或无法解析时返回 `None`。
pub fn read(path: &Path) -> Option<(String, String)> {
    if !path.exists() {
        return None;
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        let path_w = to_wide(&path.to_string_lossy());
        file.Load(pcwstr(&path_w), STGM_READ).ok()?;

        let mut target_buf = [0u16; 1024];
        link.GetPath(&mut target_buf, std::ptr::null_mut(), 0).ok()?;
        let target = from_wide(&target_buf);

        let mut args_buf = [0u16; 1024];
        link.GetArguments(&mut args_buf).ok()?;
        let arguments = from_wide(&args_buf);

        if target.is_empty() {
            return None;
        }
        Some((target, arguments))
    }
}

/// 删除快捷方式文件；不存在的文件视为已删除。
pub fn delete(path: &Path) -> bool {
    let _ = std::fs::remove_file(path);
    !path.exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

    #[test]
    fn shortcut_roundtrip() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let dir = std::env::temp_dir().join("guishi_rust_lnk_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.lnk");
        let _ = std::fs::remove_file(&path);
        let exe = r"C:\GuishiCampusNet\GuishiNetLogin.exe";
        let created = create(&path, exe, "-boot", r"C:\GuishiCampusNet", exe, "测试");
        assert!(created, "create failed");
        let (target, arguments) = read(&path).expect("read shortcut");
        assert!(
            crate::paths::same_path(Path::new(&target), Path::new(exe)),
            "target mismatch: {}",
            target
        );
        assert!(
            arguments.contains("-boot"),
            "arguments mismatch: {}",
            arguments
        );
        assert!(delete(&path) && !path.exists());
    }
}
