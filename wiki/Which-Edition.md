All three editions use the **same engine** and have the **same features**.
They only differ in how they look and how much your computer needs.

| | Copal | Copal Lite | Copal CLI |
|---|---|---|---|
| Interface | Modern, big 3D view, effects | Simple panels, plain 3D view | Terminal |
| Graphics needed | OpenGL: 2.1, GLES 2 or GL 3 core, software rendering as a fallback | The same renderer, tuned for weak graphics; software rendering as a fallback | None |
| Good for | Gaming PCs, modern laptops | Old laptops, integrated graphics | Scripts, servers, batch jobs |
| Model operations | Full | Through menus | Through commands |

Both apps draw with the same OpenGL renderer, so there is no Vulkan and no DirectX 12 to look
for. Copal Lite is the one to take when the graphics are weak: it runs on integrated graphics and
on Mesa llvmpipe, and even from a bare terminal through the `cage` kiosk compositor.

## Not sure?

- Start with **Copal**. If it feels slow or does not start, install **Copal Lite**.
- If you have no desktop at all, see [[Running Copal Lite without a desktop|Running-Without-Desktop]].
- Projects (`.copal` files) open in every edition, so you can switch at any time.
