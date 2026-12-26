Copal Lite can run on a system with **no desktop environment**, for example a minimal Linux install
on an old laptop.

## Option 1: Lite in a kiosk compositor
`cage` is a tiny Wayland compositor that runs one app full screen, straight from a text console.

```sh
sudo apt install cage      # or: sudo pacman -S cage / sudo dnf install cage
cage copal-lite
```

Works with integrated graphics. Without a GPU it uses software rendering (Mesa llvmpipe).

## Option 2: the shell, no graphics at all
No graphics at all? Use the interactive shell: the same commands as the console of the apps, with
`help`, `undo`, `redo` and every document command.

```sh
copal-cli shell my-project.copal
```

## Option 3: CLI only
Everything is available as commands — see [[Command line|Command-Line]].
