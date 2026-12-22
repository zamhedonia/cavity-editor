# Design overview to base backlog on

- Despite its name it should use linked list arrays of text lines instead of gap buffers, as I want a main selling feature to be easy indenting of several lines
- The UI should be inspired by zellij, i.e. press CTRL+v (Line Select Mode) and then a submenu appears on the bottom bar and then you can select the option with another key or go back.
- You should be able to select lines with your mouse or by holding shift and going up and down with arrow keys or hjkl and press "u" to remove indent or "i" to add indent. Stuff like that.

# Current state

### Version 0.0

- Initial data structures are set up
- Main loop is working 
- Can write to buffer
- Handles newline
- Can exit program
- Opens in a subview and closes from it

# Backlog

Currently working on 0.1 features

## Backlog for 0.1

- Change exit keybind to Ctrl+q

## Backlog for 0.2

- Add backspace handling
- Add cursor navigation
- Add unicode support

## Backlog for 0.3

- Parse file from args
- Save to file

## Backlog for 0.4

- Add UI elements

## Backlog for 0.5

- Find better loop delay condition than `std::thread::sleep(Duration::from_micros(100));`
    -> Talked to some Emulator developers, it seems like EventStream from crossterm is a good idea. (Hooking into keystroke events)

## Backlog for 0.6

- Use only one main terminal library (crossterm preferred, better documented)
