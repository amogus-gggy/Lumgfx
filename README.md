# Lumgfx

Freestanding Rust driver for the QEMU Standard VGA linear framebuffer.
It programs Bochs VBE through the x86 index/data ports and restores the
firmware's VGA text registers when the graphics session ends.
