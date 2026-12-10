Changed

- **A mutant kill finishes the busiest source file before it stops.**
  That file ships as several pulls. Each pull still fills toward about 20 operators, or about 200 changed lines. A short function in that file is not its own pull, and it is not the end of the run.
