# Design overview

- Despite its name it should use linked list arrays of text lines instead of gap buffers, as I want a main selling feature to be easy indenting of several lines
- The UI should be inspired by zellij, i.e. press CTRL+v (Line Select Mode) and then a submenu appears on the bottom bar and then you can select the option with another key or go back.
- You should be able to select lines with your mouse or by holding shift and going up and down with arrow keys or hjkl and press "u" to remove indent or "i" to add indent. Stuff like that.
