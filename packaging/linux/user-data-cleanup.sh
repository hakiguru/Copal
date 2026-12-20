# What Copal wrote for the user goes with the program: settings, autosave, print history and
# the desktop entry it made itself. The presets (printers, resins, ...) stay.
for home in $(getent passwd | awk -F: '$3 == 0 || $3 >= 1000 { print $6 }'); do
    [ -d "$home" ] || continue
    rm -f "$home/.config/copal/settings.json"
    rm -rf "$home/.local/share/copal"
    rm -f "$home/.local/share/applications/io.github.hakiguru.Copal.desktop" \
          "$home/.local/share/applications/io.github.hakiguru.Copal.Lite.desktop"
    rm -f "$home/.local/share/icons/hicolor/256x256/apps/io.github.hakiguru.Copal.png" \
          "$home/.local/share/icons/hicolor/256x256/apps/io.github.hakiguru.Copal.Lite.png"
    # The config folder goes when nothing is left in it.
    rmdir "$home/.config/copal/presets"/* "$home/.config/copal/presets" "$home/.config/copal" 2>/dev/null || true
done
