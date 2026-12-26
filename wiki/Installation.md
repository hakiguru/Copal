Get the files from the **0.4.4** release (0.4.3 until 0.4.4 is out) on the
[releases page](https://github.com/hakiguru/Copal/releases).
A mistaken release marked `v0.5.0` may be shown there as "latest"; it is not a Copal version, so
take 0.4.4 or the newest 0.4.x.
Every release has packages for Windows and the popular Linux systems.

**Full or Lite?** Full packages contain **Copal**, **Copal Lite** and the terminal tool
**copal-cli**. Packages with **lite** in the name contain only Copal Lite and copal-cli — for old
laptops and small systems. Install one or the other, not both. See [[Which edition?|Which-Edition]].

## Windows

**Installer:** download `Copal-Setup-<version>.exe` and run it. You get Start menu shortcuts for
Copal and Copal Lite. Options during setup, each a checkbox: a desktop shortcut, opening `.copal`
project files in Copal, and adding `copal-cli` to PATH (off unless you tick it). You can install
for yourself only (no admin rights needed) or for all users. The installer speaks English and
Russian.

**Portable:** `Copal-<version>-portable.exe` (or `Copal-Lite-<version>-portable.exe`) — one file,
nothing to install, just run it. `copal-<version>-windows-x86_64.zip` has all three programs.

> Windows may show "Windows protected your PC" because the installer is not signed yet.
> Click **More info → Run anyway**.

## Ubuntu, Debian, Linux Mint, Pop!_OS

```sh
sudo apt install ./copal_<version>_amd64.deb
# or the light version:
sudo apt install ./copal-lite_<version>_amd64.deb
```

Start it with `copal` from a terminal (the lite package links `copal` to Copal Lite) or from
the app menu. Remove with `sudo apt remove copal` — see [Uninstalling](#uninstalling).

## Fedora, openSUSE

```sh
sudo dnf install ./copal-<version>-1.x86_64.rpm              # Fedora
sudo zypper install ./copal-<version>-1.x86_64.rpm           # openSUSE
# or the light version:
sudo dnf install ./copal-lite-<version>-1.x86_64.rpm         # Fedora
sudo zypper install ./copal-lite-<version>-1.x86_64.rpm      # openSUSE
```

## Arch, Manjaro, EndeavourOS

Download `copal-bin.PKGBUILD` (or `copal-lite-bin.PKGBUILD`), then:

```sh
mkdir copal && cd copal
mv ~/Downloads/copal-bin.PKGBUILD PKGBUILD
makepkg -si
```

The package will also be published on the AUR, then `yay -S copal-bin` will work.

## Any Linux: AppImage

```sh
chmod +x Copal-<version>-x86_64.AppImage
./Copal-<version>-x86_64.AppImage
```

`Copal-Lite-<version>-x86_64.AppImage` starts Copal Lite.

On the first start the AppImage adds itself to your app menu (a desktop entry in
`~/.local/share/applications` and the logo in `~/.local/share/icons`), so the taskbar and the dock
show the Copal logo and "Copal Slicer". The version is in the window title, not in the entry.
Moving the AppImage is fine: the next start fixes the path. Delete
`io.github.hakiguru.Copal*.desktop` from that folder to remove the entry.

## Any Linux: Flatpak

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user copal-<version>.flatpak
flatpak run io.github.hakiguru.Copal                          # Copal
flatpak run --command=copal-lite io.github.hakiguru.Copal     # Copal Lite
```

The bundle works today: Copal slices since 0.1, and a file it sliced printed correctly on a real
printer. Submitting it to Flathub is planned (0.9); until then it does not appear in GNOME Software
or KDE Discover, and you install the bundle as shown above.

## Any Linux: by hand

`copal-<version>-linux-x86_64.tar.gz` — unpack anywhere and run `bin/copal`, `bin/copal-lite` or
`bin/copal-cli`.

## What the program needs

| Library | For |
|---|---|
| `libc6` (glibc 2.35 or newer) | the program itself |
| `libgl1` and `libegl1` (libglvnd) | the OpenGL 3D view, also with software rendering |
| `libxkbcommon0` | the keyboard |

The `.deb`, `.rpm` and AUR packages list them as dependencies, so your system installs them with
Copal. The AppImage and the `.tar.gz` expect them on your system; the Flatpak bundle takes them
from its runtime and needs a working OpenGL driver. The packages also recommend the X11 and
Wayland client libraries (`libx11-6`, `libxcursor1`, `libxrandr2`, `libxi6`, `libwayland-client0`,
`libwayland-egl1`, `libxkbcommon-x11-0`).

Copal Lite runs on the same libraries, with software rendering as a fallback, so no graphics card
is needed.

## Updating

Install the new version the same way, it replaces the old one. An apt repository (so
`sudo apt upgrade` brings updates) and the submission to Flathub are planned for 0.9.

## Uninstalling

On Linux one command takes Copal off the machine together with what it wrote for you: the settings
(`settings.json`), the autosave, the print history and the desktop entry it made itself. On Windows
the uninstaller removes the program only, and everything in `%APPDATA%\Copal` stays.

| System | Command |
|---|---|
| Ubuntu, Debian, Mint | `sudo apt remove copal` (or `copal-lite`) |
| Fedora, openSUSE | `sudo dnf remove copal` (or `copal-lite`) |
| Arch | `sudo pacman -R copal-bin` (or `copal-lite-bin`) |
| Unpacked `tar.gz` | `sudo ./uninstall.sh` in the unpacked folder |

**Your presets stay**: printers, resins and the other presets in `~/.config/copal/presets`
(Windows: `%APPDATA%\Copal\presets`) are your work and are kept. The folder goes only when
nothing is left in it. To remove them too, delete `~/.config/copal/presets`.

Windows: *Settings → Apps → Copal → Uninstall*. The folder `%APPDATA%\Copal` stays.

AppImage and Flatpak: delete the file (`flatpak uninstall io.github.hakiguru.Copal`), then
`~/.var/app/io.github.hakiguru.Copal` holds the settings and history of the Flatpak.
