# Preface

## Scope

Trace one value across Jack variables, VM segments, and machine addresses. The course teaches how representations fit together, rather than surveying every alternative.

## Courses

Start hardware with binary notation and Boolean expressions; start the software part once one host language feels routine.

## Resources

Record which simulator and version produced a reference trace. Compare the text trace rather than depending only on a GUI screenshot.

## Structure

Read the interface before the implementation: a one-bit load input means the same thing to clients regardless of the register's internal construction.

## Projects

Use a known-good component to isolate a layer before combining several unfinished components. Passing given tests is evidence about their cases, not a proof.

## The Second Edition

Pin notes to ISBN 9780262539807: this edition names chapter 3 Memory and numbers the appendices rather than lettering them.

## Acknowledgments

Trace provenance is part of reproducibility: credit and identify the source of the simulator, test fixture, and oracle separately.

## Worked check

**Question.** The emulator passes, but your integrated machine does not. What experiment comes first?

**Answer.** Run the same machine program from equivalent initial conditions and find the first divergent architectural state before changing source code.
