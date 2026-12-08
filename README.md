# The Elements of Computing Systems

Independent study notes for Noam Nisan and Shimon Schocken, *The Elements of Computing Systems: Building a Modern Computer from First Principles*, second edition (MIT Press, 2021, ISBN 978-0-262-53980-7). The [publisher’s detailed contents](https://mitpress.ublish.com/book/elements-of-computing-systems-2) and [second-edition listing](https://mitpress.mit.edu/9780262361002/the-elements-of-computing-systems/) set the scope. The notes follow the book from hardware to software and include original practice checks. They do not reproduce official project solutions.

## Read and run

From the repository root, run `python3 -m http.server 8000`, then visit [the local reader](http://localhost:8000). Find chapters in the sidebar, jump to a section, or search the notes. The reader uses pinned CDN libraries; Markdown and code are also accessible directly.

[Chapter 2’s nibble ALU lab](chapters/02.md) tests all 512 combinations of inputs and add/subtract mode. It distinguishes modulo arithmetic, carry and signed overflow. [Chapter 7’s stack evaluator](chapters/07.md) tests 625 tiny programs against ordinary 8-bit wraparound arithmetic and rejects invalid stack programs. The SystemVerilog testbench is optional and uses Icarus Verilog.

```sh
python3 examples/nibble_alu.py
rustc --edition=2021 -D warnings examples/nibble_alu.rs -o /tmp/nibble-alu
/tmp/nibble-alu
iverilog -g2012 -s tb -o /tmp/nibble.vvp examples/nibble_alu.sv
vvp /tmp/nibble.vvp
python3 examples/stack_eval.py
rustc --edition=2021 -D warnings examples/stack_eval.rs -o /tmp/stack-eval
/tmp/stack-eval
```

## Contents

### Opening

- [Preface](chapters/preface.md)

### Part I · Hardware

- [I · Hardware](chapters/part-i.md)
- [01 · Boolean Logic](chapters/01.md)
- [02 · Boolean Arithmetic](chapters/02.md)
- [03 · Memory](chapters/03.md)
- [04 · Machine Language](chapters/04.md)
- [05 · Computer Architecture](chapters/05.md)
- [06 · Assembler](chapters/06.md)

### Part II · Software

- [II · Software](chapters/part-ii.md)
- [07 · Virtual Machine I: Processing](chapters/07.md)
- [08 · Virtual Machine II: Control](chapters/08.md)
- [09 · High-Level Language](chapters/09.md)
- [10 · Compiler I: Syntax Analysis](chapters/10.md)
- [11 · Compiler II: Code Generation](chapters/11.md)
- [12 · Operating System](chapters/12.md)
- [13 · More Fun to Go](chapters/13.md)

### Appendices

- [A1 · Boolean Function Synthesis](chapters/a1.md)
- [A2 · Hardware Description Language](chapters/a2.md)
- [A3 · Test Description Language](chapters/a3.md)
- [A4 · The Hack Chip Set](chapters/a4.md)
- [A5 · The Hack Character Set](chapters/a5.md)
- [A6 · The Jack OS API](chapters/a6.md)

The [MIT license](LICENSE) covers original content and code in this repository, not the textbook, figures, official project files or test vectors.
