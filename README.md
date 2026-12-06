# BGXiong C盘清理助手

Windows C 盘垃圾文件清理工具，带图形界面。扫描常见垃圾文件，由用户手动勾选确认后再删除。

## 功能

扫描以下 9 类垃圾文件：

| 类别 | 说明 | 权限 |
|------|------|------|
| 用户临时文件 | `%TEMP%`、`%LOCALAPPDATA%\Temp` | 普通用户 |
| 系统临时文件 | `C:\Windows\Temp` | 管理员 |
| 回收站 | 回收站中的文件 | 普通用户 |
| 缩略图缓存 | Explorer 缩略图数据库 | 普通用户 |
| Prefetch | `C:\Windows\Prefetch\*.pf` | 管理员 |
| Edge 缓存 | Edge 浏览器缓存 | 普通用户 |
| Chrome 缓存 | Chrome 浏览器缓存 | 普通用户 |
| Windows 更新缓存 | `SoftwareDistribution\Download` | 管理员 |
| 系统日志 | `C:\Windows\Logs` 中的 `.log`/`.etl` | 管理员 |

**安全设计：**
- 仅扫描白名单目录，不递归整个 C 盘
- 默认全部不勾选，需用户主动选择
- 清理前二次确认对话框
- 删除失败时记录原因，不中断整批操作

## 构建

需要安装 [Rust](https://rustup.rs/)（stable 工具链）。

### 方式一：一键打包（推荐）

双击项目根目录下的 **`build.bat`**，或在命令行执行：

```powershell
.\build.bat
```

脚本会自动执行 `cargo build --release`，并将 exe 复制到 `dist\bgxiong-clear-helper.exe`。

### 方式二：手动构建

```powershell
cd bgxiong-clear-helper
cargo build --release
```

生成的可执行文件：

```
target\release\bgxiong-clear-helper.exe
```

双击即可运行，无需安装 Rust 运行时。

## 使用说明

1. 启动程序（建议清理系统目录时右键「以管理员身份运行」，或点击界面内「以管理员重新启动」）
2. 点击 **开始扫描**，等待扫描完成
3. 在 **类别总览** 中勾选要清理的类别，或进入单个类别查看/勾选文件
4. 窗口 **底部** 点击 **清理选中项**（始终可见），在确认对话框中再次确认
5. 查看清理结果（成功数、失败数、释放空间）

**界面说明：**
- 默认显示「类别总览」（仅 9 行），不会因几万文件卡顿
- 点击「查看」或左侧类别名可进入文件详情，使用虚拟滚动仅渲染可见行
- 左侧类别前的复选框可一键选中/取消整个类别
- 底部提供「全选可清理」「全不选」快捷按钮

**建议：**
- 清理浏览器缓存前，先关闭 Edge / Chrome
- 清理 Windows 更新缓存前，确认没有挂起的系统更新

## 技术栈

- Rust + [eframe](https://github.com/emilk/egui) / egui（原生 GUI）
- walkdir + rayon（并行文件扫描）
- windows crate（回收站、管理员检测）

## 许可证

MIT
