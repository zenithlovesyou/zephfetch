# zephfetch

[![Language](https://img.shields.io/badge/language-Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-6C8EBF?style=for-the-badge)](#installation)
[![License](https://img.shields.io/badge/license-MIT-8A9A5B?style=for-the-badge)](LICENSE)

A lightweight system information tool written in Rust, featuring randomly generated cat ASCII art.

zephfetch displays information about your system directly in the terminal. It detects your operating system, hardware, installed package managers, and more.

This is a complete Rust rewrite of the original zephfetch.

## Features

- System information including OS, kernel, hostname, CPU, memory, and uptime
- Automatic operating system and distribution detection
- Detection of 27+ package managers
- 12 randomly selected cat ASCII art variants
- 10 different output themes
- Image and GIF rendering through [chafa](https://github.com/hpjansson/chafa)
- Extended system information
- Built-in self-updater
- SHA256 checksum verification
- Cross-platform support

## Installation

Precompiled binaries are available for supported platforms. You can also build zephfetch from source if you prefer.

**You do not need Rust or Cargo when installing a precompiled binary.**

Get the latest version from the [Releases page](https://github.com/zenithlovesyou/zephfetch/releases/latest).

### Linux

Linux binaries are available for x86_64 and ARM64 systems.

| Architecture | Download |
|---|---|
| x86_64 | [zephfetch-linux-x86_64](https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-linux-x86_64) |
| ARM64 / AArch64 | [zephfetch-linux-aarch64](https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-linux-aarch64) |

#### Option 1: Install using the terminal

This method works on most Linux distributions.

First, open your terminal and install curl if you don't already have it.

**Debian / Ubuntu / Linux Mint / Pop!_OS / Zorin OS / elementary OS / Kali / MX Linux**

```bash
sudo apt update
sudo apt install curl
```

**Arch Linux / Manjaro / EndeavourOS / Garuda / CachyOS / ArcoLinux**

```bash
sudo pacman -Syu
sudo pacman -S curl
```

**Fedora / Nobara / Rocky Linux / AlmaLinux / CentOS Stream**

```bash
sudo dnf install curl
```

**Older RHEL-based systems using YUM**

```bash
sudo yum install curl
```

**openSUSE Leap / Tumbleweed / SUSE Linux Enterprise**

```bash
sudo zypper refresh
sudo zypper install curl
```

**Alpine Linux**

```bash
sudo apk update
sudo apk add curl
```

**Void Linux**

```bash
sudo xbps-install -S
sudo xbps-install curl
```

**Gentoo**

```bash
sudo emerge --ask net-misc/curl
```

**Solus**

```bash
sudo eopkg install curl
```

**NixOS**

```bash
nix-shell -p curl
```

**GNU Guix**

```bash
guix install curl
```

**Slackware**

Install curl using your configured package source or SlackBuilds.

**FreeBSD**

```bash
sudo pkg install curl
```

**Termux**

```bash
pkg update
pkg install curl
```

#### Download and install

Once curl is available, copy and paste the following command.

It automatically detects whether your system uses x86_64 or ARM64 and downloads the appropriate binary.

```bash
mkdir -p "$HOME/.local/bin"

arch="$(uname -m)"

case "$arch" in
    x86_64|amd64)
        asset="zephfetch-linux-x86_64"
        ;;
    aarch64|arm64)
        asset="zephfetch-linux-aarch64"
        ;;
    *)
        echo "Unsupported architecture: $arch"
        exit 1
        ;;
esac

curl -fL "https://github.com/zenithlovesyou/zephfetch/releases/latest/download/$asset" \
    -o "$HOME/.local/bin/zephfetch"

chmod +x "$HOME/.local/bin/zephfetch"
```

This downloads zephfetch into `~/.local/bin` and makes it executable.

#### Add zephfetch to PATH

If you get a `command not found` error when running zephfetch, your terminal probably cannot find the installation directory.

For Bash or Zsh:

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.profile
source ~/.profile
```

For Fish:

```fish
fish_add_path ~/.local/bin
```

If the command still isn't recognized, close and reopen your terminal.

Now run:

```bash
zephfetch
```

#### Option 2: Download manually

You can also download the binary directly without using curl.

1. Open the [latest releases page](https://github.com/zenithlovesyou/zephfetch/releases/latest).
2. Find the Linux binary matching your architecture.
3. Download the file.
4. Open a terminal in the download directory.
5. Make the file executable:

```bash
chmod +x zephfetch-linux-x86_64
```

6. Move it into a directory in your PATH:

```bash
mkdir -p "$HOME/.local/bin"
mv zephfetch-linux-x86_64 "$HOME/.local/bin/zephfetch"
```

7. Run it:

```bash
zephfetch
```

If you downloaded the ARM64 version, use its filename instead.

#### Supported Linux distributions

The standalone Linux binaries are intended for use across many distributions, including:

| Distribution family | Examples |
|---|---|
| Debian-based | Debian, Ubuntu, Linux Mint, Pop!_OS, Zorin OS, elementary OS, Kali, MX Linux, Raspberry Pi OS |
| Arch-based | Arch Linux, Manjaro, EndeavourOS, Garuda, CachyOS, ArcoLinux |
| Fedora-based | Fedora, Nobara |
| RHEL-based | Rocky Linux, AlmaLinux, CentOS Stream, Oracle Linux |
| SUSE-based | openSUSE Leap, openSUSE Tumbleweed, SUSE Linux Enterprise |
| Independent | Alpine, Void, Gentoo, Solus, Slackware |
| Declarative | NixOS, GNU Guix |
| BSD | FreeBSD |

Other distributions can use the same manual installation method if they support the binary's architecture and required system libraries.

These are installation methods for the standalone executable, not native packages in each distribution's repositories.

### macOS

Precompiled binaries are available for Intel and Apple Silicon.

| Architecture | Download |
|---|---|
| Intel | [zephfetch-macos-x86_64](https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-macos-x86_64) |
| Apple Silicon | [zephfetch-macos-aarch64](https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-macos-aarch64) |

#### Install using Terminal

Open Terminal and paste:

```bash
mkdir -p "$HOME/.local/bin"

arch="$(uname -m)"

case "$arch" in
    x86_64)
        asset="zephfetch-macos-x86_64"
        ;;
    arm64)
        asset="zephfetch-macos-aarch64"
        ;;
    *)
        echo "Unsupported architecture: $arch"
        exit 1
        ;;
esac

curl -fL "https://github.com/zenithlovesyou/zephfetch/releases/latest/download/$asset" \
    -o "$HOME/.local/bin/zephfetch"

chmod +x "$HOME/.local/bin/zephfetch"
```

Add the installation directory to PATH if necessary:

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

Run:

```bash
zephfetch
```

If macOS blocks the downloaded executable, check its security settings and verify that you downloaded it from the official release page.

### Windows

Download the latest Windows executable:

[Download zephfetch-windows-x86_64.exe](https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-windows-x86_64.exe)

#### Install using PowerShell

Open PowerShell and paste:

```powershell
$dir = "$env:LOCALAPPDATA\Programs\zephfetch"

New-Item -ItemType Directory -Force -Path $dir | Out-Null

Invoke-WebRequest `
    -Uri "https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-windows-x86_64.exe" `
    -OutFile "$dir\zephfetch.exe"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")

if (($userPath -split ';') -notcontains $dir) {
    $newPath = (@($userPath -split ';') + $dir | Where-Object { $_ }) -join ';'
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
}
```

Close and reopen PowerShell so Windows loads the updated PATH.

Run:

```powershell
zephfetch
```

#### Manual installation

1. Download `zephfetch-windows-x86_64.exe` from the [Releases page](https://github.com/zenithlovesyou/zephfetch/releases/latest).
2. Create a folder for the executable, for example `C:\Tools\zephfetch`.
3. Move the downloaded file into that folder.
4. Rename it to `zephfetch.exe`.
5. Add the folder to your Windows PATH environment variable.
6. Open a new terminal and run:

```powershell
zephfetch
```

### Termux

Termux runs on Android and provides a Linux-like terminal environment.

Install curl:

```bash
pkg update
pkg install curl
```

For compatible ARM64 environments, you can try the Linux ARM64 release:

```bash
curl -fL \
    https://github.com/zenithlovesyou/zephfetch/releases/latest/download/zephfetch-linux-aarch64 \
    -o "$PREFIX/bin/zephfetch"

chmod +x "$PREFIX/bin/zephfetch"
```

Run:

```bash
zephfetch
```

The regular Linux binary may not work in every Termux environment because Android uses a different system runtime. If it fails, build from source with a compatible Android target.

### Build from source

If you prefer compiling zephfetch yourself, you can build it using Rust and Cargo.

First, install Git and Rust.

Install Rust using [rustup](https://rustup.rs/).

Then clone the repository:

```bash
git clone https://github.com/zenithlovesyou/zephfetch.git
cd zephfetch
cargo build --release
```

The compiled executable will be located at:

```text
target/release/zephfetch
```

You can copy the executable into a directory included in your PATH.

## Usage

Run zephfetch without any arguments:

```bash
zephfetch
```

### Extended information

Use `--more-info` to display additional system information.

```bash
zephfetch --more-info
```

This includes additional details such as:

- Host
- Display resolution
- CPU
- GPU
- Swap
- Shell
- Terminal
- Uptime

### Themes

zephfetch includes 10 different output themes.

| Theme | Name |
|---|---|
| `thm1` | Box |
| `thm2` | Side |
| `thm3` | Tree |
| `thm4` | Clean (default) |
| `thm5` | Card |
| `thm6` | Vertical |
| `thm7` | Dots |
| `thm8` | Retro |
| `thm9` | JSON |
| `thm10` | Compact |

### Image rendering

Image rendering is supported through [chafa](https://github.com/hpjansson/chafa).

Install chafa using your distribution's package manager:

| Distribution | Command |
|---|---|
| Debian / Ubuntu | `sudo apt install chafa` |
| Arch | `sudo pacman -S chafa` |
| Fedora | `sudo dnf install chafa` |
| openSUSE | `sudo zypper install chafa` |
| Alpine | `sudo apk add chafa` |
| Void | `sudo xbps-install chafa` |
| Gentoo | `sudo emerge media-gfx/chafa` |
| macOS | `brew install chafa` |

For example, to display a GIF:

```bash
ZEPHFETCH_GIF_DURATION=5 zephfetch --image cat.gif
```

Image and animation support depends on the capabilities of your installed chafa version and terminal.

## Package manager detection

zephfetch automatically detects installed package managers.

Supported package managers include:

- pacman
- apt
- dpkg
- dnf
- yum
- zypper
- emerge
- nix
- flatpak
- snap
- apk
- xbps
- brew
- port
- eopkg
- guix
- pkg
- cargo
- gem
- npm
- pip
- winget
- choco

And more.

## Updating

zephfetch includes a built-in self-update feature.

```bash
zephfetch --update
```

The updater checks for newer releases and verifies downloaded files using SHA256 checksums.

## Uninstalling

Removing zephfetch is simple. Delete the executable from its installation directory.

**Linux:**

```bash
rm -f "$HOME/.local/bin/zephfetch"
```

**macOS:**

```bash
rm -f "$HOME/.local/bin/zephfetch"
```

**Windows PowerShell:**

```powershell
Remove-Item "$env:LOCALAPPDATA\Programs\zephfetch\zephfetch.exe"
```

You can also remove the installation directory from your PATH if you no longer need it.

**Termux:**

```bash
rm -f "$PREFIX/bin/zephfetch"
```

## Bug reports

zephfetch has been rewritten in Rust, so there may still be bugs or platform-specific issues.

If you encounter a problem, please open an issue:

[Report a bug](https://github.com/zenithlovesyou/zephfetch/issues)

When reporting a bug, include:

- Operating system and distribution
- System architecture
- zephfetch version
- Command you ran
- Error messages or unexpected output

Bug reports, suggestions, and contributions are welcome.

## License

This project is licensed under the MIT License.

See [LICENSE](LICENSE) for details.

## Links

- [GitHub Repository](https://github.com/zenithlovesyou/zephfetch)
- [Latest Releases](https://github.com/zenithlovesyou/zephfetch/releases/latest)
- [Report an Issue](https://github.com/zenithlovesyou/zephfetch/issues)

anyways i love you mwahhh
