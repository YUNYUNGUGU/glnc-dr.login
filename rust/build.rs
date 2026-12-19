fn main() {
    println!("cargo:rerun-if-changed=../guishi.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../guishi.ico");
    res.set("ProductName", "桂林师院校园网自动登录");
    res.set("FileDescription", "桂林师范学院校园网自动登录工具");
    res.set("FileVersion", "2.0.0.0");
    res.set("ProductVersion", "2.0.0.0");
    res.set("CompanyName", "");
    // Common-Controls v6 与 dpiAware 决定系统对话框与控件的外观及坐标缩放语义
    res.set_manifest(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="2.0.0.0" processorArchitecture="*" name="GuishiNetLogin" type="win32"/>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware>
    </windowsSettings>
  </application>
</assembly>
"#,
    );
    if let Err(e) = res.compile() {
        eprintln!("winresource compile failed: {e}");
    }
}
