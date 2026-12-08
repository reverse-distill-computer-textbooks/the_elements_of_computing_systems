# II · Software

## II.1 A first Jack program

Call output services through their interface rather than assuming a display address. For a progress counter, keep number formatting separate from screen position.

## II.2 The translation pipeline

Jack becomes VM instructions; the VM can be emulated or translated into assembly and then binary. Inspect the earliest representation that disagrees.

## Worked check

**Question.** The same VM text works on a VM emulator but not as a binary.

**Answer.** Compare stack and memory effects against the earliest divergent machine trace; changing the Jack compiler does not address a disagreement on identical VM input.
