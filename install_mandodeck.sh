#!/usr/bin/env bash
set -euo pipefail

GITHUB_REPO="Flimando/MandoDeck"
if [ -t 1 ]; then
    RED="\033[0;31m"
    GREEN="\033[0;32m"
    YELLOW="\033[0;33m"
    BLUE="\033[0;34m"
    BOLD="\033[1m"
    RESET="\033[0m"
else
    RED=""
    GREEN=""
    YELLOW=""
    BLUE=""
    BOLD=""
    RESET=""
fi

trap 'echo -e "${YELLOW}Need help? Join the Discord: ${BLUE}https://discord.gg/26Nf8rHvaj${RESET}"' EXIT

msg_info() { echo -e "${BLUE}[*]${RESET} $*"; }
msg_ok() { echo -e "${GREEN}[✓] $*${RESET}"; }
msg_warn() { echo -e "${YELLOW}[!] $*${RESET}"; }
msg_error() { echo -e "${RED}[✗] $*${RESET}" >&2; }

has_cmd() { command -v "$1" >/dev/null 2>&1; }

confirm() {
    printf "%b$1 [y/N]: %b" "$YELLOW$BOLD" "$RESET"
    local ans
    if [ -r /dev/tty ]; then
        read -r ans </dev/tty
    else
        read -r ans
    fi
    case "$ans" in
    [yY] | [yY][eE][sS]) return 0 ;;
    *) return 1 ;;
    esac
}

tty_stdin() {
    if [ -r /dev/tty ]; then
        "$@" </dev/tty
    else
        "$@"
    fi
}

detect_family() {
    if has_cmd rpm-ostree || grep -qi "universal blue" /etc/os-release 2>/dev/null; then
        echo "ublue"
    elif has_cmd pacman; then
        echo "arch"
    elif has_cmd zypper || has_cmd dnf || has_cmd rpm; then
        echo "rpm"
    elif has_cmd apt-get || has_cmd dpkg; then
        echo "debian"
    else
        echo "unknown"
    fi
}

fetch_latest_asset() {
    local ext="$1"
    local api_url="https://api.github.com/repos/${GITHUB_REPO}/releases/latest"
    local arch arch_deb arch_rpm arch_pattern download_url

    arch="$(uname -m)"
    case "$arch" in
    x86_64)
        arch_deb="amd64"
        arch_rpm="x86_64"
        ;;
    aarch64)
        arch_deb="arm64"
        arch_rpm="aarch64"
        ;;
    *)
        msg_error "Unsupported architecture $arch"
        exit 1
        ;;
    esac

    if [ "$ext" = "deb" ]; then
        arch_pattern="${arch_deb}"
    else
        arch_pattern="${arch_rpm}"
    fi

    if has_cmd curl; then
        download_url=$(curl -s --retry 3 --retry-delay 3 "$api_url" |
            grep -Eo "https://github.com/Flimando/MandoDeck/releases/download/[^ \"]+${arch_pattern}\.${ext}([^\"]*)" |
            head -n1 || true)
    elif has_cmd wget; then
        download_url=$(wget -qO- --tries=3 "$api_url" |
            grep -Eo "https://github.com/Flimando/MandoDeck/releases/download/[^ \"]+${arch_pattern}\.${ext}([^\"]*)" |
            head -n1 || true)
    fi

    if [ -n "$download_url" ]; then
        echo "$download_url"
    else
        msg_error "Failed to find a .${ext} release asset for arch $arch"
        return 1
    fi
}

download_with_retry() {
    local url="$1"
    local dest="$2"

    if has_cmd curl; then
        curl -fL --retry 3 --retry-delay 3 -o "$dest" "$url"
    else
        wget --tries=3 -O "$dest" "$url"
    fi
}

reload_udev_rules() {
    msg_info "Reloading udev rules"
    if ! sudo udevadm control --reload-rules || ! sudo udevadm trigger; then
        msg_error "Failed to reload udev rules; you may be able to restart your computer instead"
        return 0
    fi
    msg_ok "Reloaded udev rules"
}

install_deb() {
    local dl tmpf
    dl=$(fetch_latest_asset "deb")
    msg_info "Downloading ${dl##*/}"
    tmpf="$(mktemp --suffix=.deb)"
    download_with_retry "$dl" "$tmpf"
    msg_ok "Downloaded ${dl##*/}"

    msg_info "Installing .deb package"
    tty_stdin sudo apt-get install --fix-broken "$tmpf"
    rm -f "$tmpf"
    msg_ok "Installed .deb package"

    reload_udev_rules
}

install_rpm() {
    local dl tmpf
    dl=$(fetch_latest_asset "rpm")
    msg_info "Downloading ${dl##*/}"
    tmpf="$(mktemp --suffix=.rpm)"
    download_with_retry "$dl" "$tmpf"
    msg_ok "Downloaded ${dl##*/}"

    msg_info "Installing .rpm package"
    if has_cmd zypper; then
        tty_stdin sudo zypper install --allow-unsigned-rpm "$tmpf"
    elif has_cmd dnf; then
        tty_stdin sudo dnf install --nogpgcheck "$tmpf"
    else
        tty_stdin sudo rpm -i --nosignature "$tmpf"
    fi
    rm -f "$tmpf"
    msg_ok "Installed .rpm package"

    reload_udev_rules
}

install_arch() {
    local dl tmpf
    dl=$(fetch_latest_asset "pkg.tar.zst")
    tmpf="$(mktemp --suffix=.pkg.tar.zst)"
    download_with_retry "$dl" "$tmpf"
    tty_stdin sudo pacman -U "$tmpf"
    rm -f "$tmpf"
    reload_udev_rules
}

install_wine_if_needed() {
    if has_cmd wine; then
        msg_info "Wine already installed"
        return
    fi

    if confirm "Wine is required for some plugins. If you're not sure if you need to install Wine, you can run this script again later. Install Wine now?"; then
        msg_info "Installing Wine"
        case "$PKG_FAMILY" in
        debian)
            tty_stdin sudo apt-get update
            tty_stdin sudo apt-get install wine
            ;;
        rpm | ublue)
            if has_cmd rpm-ostree; then
                tty_stdin sudo rpm-ostree install wine wine-mono
            elif has_cmd zypper; then
                tty_stdin sudo zypper install wine wine-mono
            elif has_cmd dnf; then
                tty_stdin sudo dnf install wine wine-mono
            else
                msg_error "No supported package manager found to install Wine; please install it manually"
            fi
            ;;
        arch)
            tty_stdin sudo pacman -S --needed wine wine-mono
            ;;
        *)
            msg_error "No supported package manager found to install Wine; please install it manually"
            ;;
        esac
        msg_ok "Installed Wine"
    else
        msg_warn "Not installing Wine"
    fi
}

install_node_if_needed() {
    if has_cmd node; then
        msg_info "Node.js already installed"
        return
    fi

    if confirm "Node.js is required for some plugins. If you're not sure if you need to install Node.js, you can run this script again later. Install Node.js now?"; then
        msg_info "Installing Node.js"
        case "$PKG_FAMILY" in
        debian)
            tty_stdin sudo apt-get update
            tty_stdin sudo apt-get install nodejs npm
            ;;
        rpm | ublue)
            if has_cmd rpm-ostree; then
                tty_stdin sudo rpm-ostree install nodejs npm
            elif has_cmd zypper; then
                tty_stdin sudo zypper install nodejs npm
            elif has_cmd dnf; then
                tty_stdin sudo dnf install nodejs npm
            else
                msg_error "No supported package manager found to install Node.js; please install it manually"
            fi
            ;;
        arch)
            tty_stdin sudo pacman -S --needed nodejs npm
            ;;
        *)
            msg_error "No supported package manager found to install Node.js; please install it manually"
            ;;
        esac
        msg_ok "Installed Node.js"
    else
        msg_warn "Not installing Node.js"
    fi
}

if [ -n "${MANDODECK_PKG_FAMILY:-}" ]; then
    PKG_FAMILY="$MANDODECK_PKG_FAMILY"
    case "$PKG_FAMILY" in
    debian | rpm | arch | ublue)
        msg_info "Using package family '${PKG_FAMILY}' from the MANDODECK_PKG_FAMILY environment variable"
        ;;
    *)
        msg_error "Invalid MANDODECK_PKG_FAMILY value '${PKG_FAMILY}'"
        msg_error "Supported values: debian, rpm, arch, ublue"
        exit 1
        ;;
    esac
else
    PKG_FAMILY="$(detect_family)"
    msg_info "Detected '${PKG_FAMILY}' package family (set the MANDODECK_PKG_FAMILY environment variable to debian, rpm, arch, or ublue to override)"
fi

case "$PKG_FAMILY" in
debian)
    install_deb
    ;;
rpm)
    install_rpm
    ;;
arch)
    install_arch
    ;;
*)
    msg_error "No native package method available. See https://github.com/Flimando/MandoDeck/releases"
    exit 1
    ;;
esac

install_wine_if_needed
install_node_if_needed

msg_ok "Installation complete!"
echo -e "${YELLOW}If you enjoy MandoDeck, please consider starring the project on GitHub: ${BLUE}https://github.com/${GITHUB_REPO}${RESET}"

if confirm "Launch MandoDeck now?"; then
    mandodeck &
fi
