"""Verify GIO launcher discovery and GTK icon lookup in an isolated user install."""
import os
from pathlib import Path

import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gio, Gtk

app_id = "com.github.anothermist.MistyMedia"
data = Path(os.environ["XDG_DATA_HOME"])
app = Gio.DesktopAppInfo.new(app_id + ".desktop")
assert app is not None, "GIO could not find Misty Media"
assert Path(app.get_filename()) == data / "applications" / (app_id + ".desktop")
assert app.get_startup_wm_class() == app_id
assert app.get_executable() == str(Path.home() / ".local/bin/misty-media")
assert app.should_show()
assert app_id in app.get_icon().get_names()

theme = Gtk.IconTheme.new()
theme.set_custom_theme("hicolor")
theme.prepend_search_path(str(data / "icons"))
for size in (32, 64, 128, 256):
    info = theme.lookup_by_gicon(app.get_icon(), size, Gtk.IconLookupFlags.FORCE_SIZE)
    assert info is not None, f"Missing launcher icon at {size}px"
    icon = Path(info.get_filename())
    assert icon.is_relative_to(data / "icons"), icon
    pixels = info.load_icon()
    assert pixels.get_width() == pixels.get_height() == size
    assert pixels.get_has_alpha()
    print(f"{size}px · {icon.name}")
