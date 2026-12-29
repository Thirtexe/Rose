# Rose <img width="35" height="35" alt="1000081982" src="https://github.com/user-attachments/assets/da930919-8d73-4601-b6c8-e3d0d4e85c9a" />


**Rose** is a programming language for working with logic gates, and this repository contains its engine: a fast, line-by-line interpreter written in Rust.

Rose has three building blocks: built-in gates, variables, and user-defined gates. It has no conditions and no loops, so programs stay short and easy to read.

```
gat sum(a, b): xor(a, b)      \ sum bit
gat carry(a, b): and(a, b)    \ carry bit

va x: 1
va y: 1

log(sum(x, y))                \ prints 0
log(carry(x, y))              \ prints 1
```

```
output:
[0, 1]
```

## Contents

- [What's new in v0.1.1](#whats-new-in-v011)
- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Language tutorial](#language-tutorial)
  - [Programs and comments](#programs-and-comments)
  - [Values](#values)
  - [Built-in gates](#built-in-gates)
  - [Output with log](#output-with-log)
  - [Gates inside gates](#gates-inside-gates)
  - [Variables](#variables)
  - [User-defined gates](#user-defined-gates)
  - [Naming rules](#naming-rules)
- [Program output](#program-output)
- [Errors](#errors)
- [Common mistakes](#common-mistakes)
- [Example programs](#example-programs)
- [Limitations](#limitations)
- [Performance](#performance)
- [How it works](#how-it-works)
- [Author](#author)
- [License](#license)

## What's new in v0.1.1

- **Variables can be changed.** Write `name: value` to give an existing variable a new value.
- **End-of-line comments.** Write `\` after a statement and the rest of the line is ignored.
- **Breaking change: the comment character is now `\`.** A line starting with `/` is no longer a comment.
- **Negative numbers give a clear error** instead of failing in a confusing way.
- **Stricter name checks.** A variable cannot be named like a gate, a built-in gate, or the keywords `va` and `gat`. A gate cannot use the keywords as its name, and a gate cannot have the same parameter name twice.
- **Spaces around the colon are free** in `va`, `gat` and variable changes.
- **Lower memory use on very large inputs.** See [Performance](#performance).

## Features

- 8 built-in gates: `and`, `or`, `not`, `nand`, `nor`, `xor`, `xnor`, `log`
- Variables with `va`, and changing them later
- User-defined gates with parameters using `gat`
- Gates can be nested and can call other gates
- Full-line and end-of-line comments
- Stops at the first error and reports the line number
- Plain text output or JSON output (`--json`)
- Regular expressions are compiled once and reused, so execution stays fast

## Installation

Requirements: **Rust 1.80 or newer**.

Dependencies used by the engine:

```toml
[dependencies]
regex = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
clap = { version = "4", features = ["derive"] }
```

Build:

```bash
git clone https://github.com/Thirtexe/Rose.git
cd Rose
cargo build --release
```

The binary is created in `target/release/` and is named after the package in `Cargo.toml`. This README calls it `rose-engine`.

## Usage

```bash
rose-engine <FILE> [--json]
```

| Argument | Description |
|---|---|
| `FILE` | Path to the Rose program. The extension must be `.roz` or `.txt`. |
| `--json` | Print the result as JSON instead of plain text. |
| `-h`, `--help` | Show help. |
| `-V`, `--version` | Show the version. |

Example:

```bash
rose-engine half_adder.roz
rose-engine half_adder.roz --json
```

The exit code is `0` when the program finishes without errors and `1` when a Rose error stops it.

## Language tutorial

### Programs and comments

A Rose program is a text file. Each line is one statement.

- Empty lines (and lines with only spaces) are ignored.
- **Comments start with a backslash `\`.** A line that starts with `\` is ignored completely.
- A comment can also follow a statement. Everything after the `\` is ignored.
- Spaces at the start and end of a line are ignored.
- Uppercase and lowercase are the same: `AND(1, 1)` and `and(1, 1)` are identical.
- Do not put a space between a name and its parenthesis: `and(1, 0)` is correct, `and (1, 0)` is an error.
- Spaces after commas are allowed: `and(1, 0)` and `and(1,0)` are both correct.
- The program runs line by line and **stops at the first error**. Remaining lines do not run. Outputs recorded before the error are kept.

```
\ this is a full-line comment
log(1)               \ this is an end-of-line comment
va x: 1              \ so is this
```

### Values

A logic value is `0` (false) or `1` (true).

In gates, any number greater than `1` is treated as `1`:

```
log(5)       \ outputs 1
and(5, 3)    \ evaluates to 1
```

Numbers must be integers from `0` to `32767`. **Negative numbers are rejected** with an error. Decimals are not supported.

### Built-in gates

| Gate | Inputs | Output is `1` when |
|---|---|---|
| `and(a, b)` | 2 | both inputs are `1` |
| `or(a, b)` | 2 | at least one input is `1` |
| `not(a)` | 1 | the input is `0` |
| `nand(a, b)` | 2 | `and` would give `0` |
| `nor(a, b)` | 2 | `or` would give `0` |
| `xor(a, b)` | 2 | the inputs are different |
| `xnor(a, b)` | 2 | the inputs are equal |
| `log(a)` | 1 | (adds the value to the output, see below) |

Truth table:

| a | b | and | or | nand | nor | xor | xnor |
|:-:|:-:|:---:|:--:|:----:|:---:|:---:|:----:|
| 0 | 0 | 0 | 0 | 1 | 1 | 0 | 1 |
| 0 | 1 | 0 | 1 | 1 | 0 | 1 | 0 |
| 1 | 0 | 0 | 1 | 1 | 0 | 1 | 0 |
| 1 | 1 | 1 | 1 | 0 | 0 | 0 | 1 |

| a | not |
|:-:|:---:|
| 0 | 1 |
| 1 | 0 |

### Output with log

Only `log` adds something to the program output. Other gates only compute a value.

```
\ computed, nothing is added to the output
and(1, 1)

\ 1 is added to the output
log(and(1, 1))
```

Each `log` appends one value to the output list, in execution order:

```
log(1)
log(0)
log(1)
```

```
output:
[1, 0, 1]
```

### Gates inside gates

Any gate input can itself be a gate. The inner gate is evaluated first.

```
log(and(or(1, 0), not(0)))
```

1. `or(1, 0)` gives `1`
2. `not(0)` gives `1`
3. `and(1, 1)` gives `1`
4. `log(1)` outputs `1`

### Variables

Create a variable with `va`:

```
va name: value
```

The value can be a number, a gate, a user-defined gate, or another variable.

```
va a: 1
va b: 0
va c: and(a, b)
va d: c
log(c)
```

**Change a variable** by writing its name, a colon and the new value, without `va`:

```
va a: 1
log(a)
a: 0
log(a)
```

```
output:
[1, 0]
```

Rules:

- The value is computed at the moment of the assignment, then stored.
- `va` creates a variable. Using `va` with a name that already exists is an error.
- `name: value` changes a variable. It is an error if the variable does not exist yet.
- A variable must be created before it is used.
- Spaces around the colon are free: `va x: 1`, `va x : 1` and `va x:1` are all correct.
- A user-defined gate that uses an outer variable sees the variable's current value at the moment the gate is called.

```
va mode: 1
gat show(x): and(x, mode)
log(show(1))
mode: 0
log(show(1))
```

```
output:
[1, 0]
```

### User-defined gates

```
gat name(param1, param2, ...): body
```

The body is one expression: a gate, a user-defined gate, a number, or a parameter.

```
gat my_xor(a, b): and(or(a, b), nand(a, b))
log(my_xor(1, 0))
log(my_xor(1, 1))
```

```
output:
[1, 0]
```

Rules:

- When calling a gate, the number of inputs must equal the number of parameters.
- A parameter only has meaning inside the body of its own gate.
- The body can use built-in gates, other user-defined gates, and variables defined outside.
- A gate used inside a body must be defined by the time the body is executed.
- A gate cannot be defined twice.
- Parameter names inside one gate must be different from each other.
- A gate can have zero parameters:

  ```
  gat one(): 1
  log(one())
  ```

- No space between the gate name and the parenthesis: `gat f(a): ...`
- Spaces around the colon are free.

User-defined gates can use other user-defined gates:

```
gat my_nand(a, b): not(and(a, b))
gat is_same(a, b): not(xor(a, b))
gat both_same(a, b, c): and(is_same(a, b), is_same(b, c))
log(both_same(1, 1, 1))
```

```
output:
[1]
```

### Naming rules

Variable names, gate names and parameter names all follow the same rule:

- Only letters `a-z` and `_`. **Digits are not allowed.**
- Valid: `x`, `_x`, `my_var`, `full_sum`
- Invalid: `x2`, `gate1`, `nand2`

Reserved names cannot be used for variables, gates, or parameters:

- the built-in gates: `and`, `or`, `not`, `nand`, `nor`, `xor`, `xnor`, `log`
- the names of gates you have already created (for variables and parameters)
- the keywords `va` and `gat` (for variables and gates)

## Program output

### Plain text (default)

On success:

```
output:
[1, 0]
```

On error, the message ends with the line number in brackets:

```
ERR -> Unknown name: x [3]
```

### JSON (`--json`)

```json
{
  "success": true,
  "output": [
    1,
    0
  ],
  "error": null,
  "time": 0.017
}
```

| Field | Meaning |
|---|---|
| `success` | `true` if there was no error, `false` otherwise |
| `output` | List of `log` values, in execution order |
| `error` | Error message with the line number, or `null` |
| `time` | Execution time in seconds, rounded to 3 decimals (`0.017` = 17 ms) |

Problems with the file itself (wrong extension, file not found) are printed as plain text, even with `--json`.

## Errors

| Message | Meaning |
|---|---|
| `Unknown name: x` | `x` is neither a variable nor a defined gate. Also shown for a number above `32767`. |
| `'g' needs 2 argument(s), got 1 -> give 'g' 2 argument(s)` | Wrong number of inputs. |
| `You can't use negative numbers -> only use 1 and 0` | A negative number was used. |
| `Variable 'x' already exists -> use another name` | `va` was used with a name that already exists. |
| `Invalid va value changing -> Create 'x' first` | `x: value` was used before the variable was created. |
| `You can't create va named 'x' (reserved) -> use another name` | The variable name is a built-in gate or an existing gate. |
| `You can't use va named 'x' (reserved) -> use another name` | A variable change uses a built-in gate name or an existing gate name. |
| `You can't use the keywords for va name -> use another name` | The variable is named `va` or `gat`. |
| `You can't use the keywords for gate name -> use another name` | The gate is named `va` or `gat`. |
| `You can't recreate the 'g' gate -> use another name` | The gate already exists, or its name is a built-in gate. |
| `'g' can't have parameter named 'a' (reserved) -> use another name` | The parameter name is reserved. |
| `You can't define 'a' twice -> don't use similar names` | The same parameter name appears twice. |
| `Code gets too deep -> ...` | Evaluation went deeper than 200 levels. |
| `Unknown gate call syntax ...` | The gate call has the wrong form, for example a missing parenthesis or a space before the parenthesis. |
| `Invalid Gate creation -> use 'gat gate_name([parameters]): gate/value'` | The `gat` definition has the wrong form. |
| `Unknown va creation syntax -> use 'va va_name: value'` | The `va` definition has the wrong form. |
| `Invalid file type -> use a '.roz' or '.txt' file` | The file extension is not supported. |
| `File doesn't exist -> create it first` | The file was not found. |

## Common mistakes

| Mistake | Example | Error |
|---|---|---|
| Space before the parenthesis | `and (1, 0)` | `Unknown gate call syntax` |
| Digit in a name | `va x2: 1` or `gat g1(a): a` | `Unknown va creation syntax` or `Invalid Gate creation` |
| Using a variable before creating it | `log(x)` then `va x: 1` | `Unknown name: x` |
| Using `va` again to change a variable | `va x: 1` then `va x: 0` | `Variable 'x' already exists` (write `x: 0` instead) |
| Changing a variable that does not exist | `x: 0` | `Invalid va value changing -> Create 'x' first` |
| Negative number | `log(-1)` | `You can't use negative numbers` |
| Wrong number of inputs | `and(1)` or `not(1, 0)` | `... needs N argument(s) ...` |
| The old comment style | `/ note` | `Unknown name: / note` (use `\ note`) |
| The same parameter twice | `gat f(a, a): a` | `You can't define 'a' twice` |
| A name that is reserved | `va and: 1` | `You can't create va named 'and' (reserved)` |

## Example programs

### Half adder

```
\ half adder
gat sum(a, b): xor(a, b)
gat carry(a, b): and(a, b)
va x: 1
va y: 1
log(sum(x, y))
log(carry(x, y))
```

Output: `[0, 1]`

### Full adder

```
gat full_sum(a, b, c): xor(xor(a, b), c)
gat full_carry(a, b, c): or(and(a, b), and(c, xor(a, b)))
va a: 1
va b: 0
va c: 1
log(full_sum(a, b, c))
log(full_carry(a, b, c))
```

Output: `[0, 1]`

### Building xor from basic gates

```
\ xor = (a or b) and not (a and b)
gat my_xor(a, b): and(or(a, b), not(and(a, b)))
log(my_xor(0, 0))
log(my_xor(0, 1))
log(my_xor(1, 0))
log(my_xor(1, 1))
```

Output: `[0, 1, 1, 0]`

### Changing a variable

```
va signal: 0
log(signal)           \ 0
signal: not(signal)   \ now 1
log(signal)           \ 1
signal: not(signal)   \ back to 0
log(signal)           \ 0
```

Output: `[0, 1, 0]`

## Limitations

- No conditions and no loops.
- One line is one statement. Multi-line statements do not exist.
- The body of a user-defined gate is a single expression. A gate cannot change a variable.
- A gate cannot call itself, even indirectly through other gates. Since Rose has no condition to stop it, it would never end. When the evaluation depth passes 200, the engine stops with `Code gets too deep`. Deeply nested expressions count toward the same limit.
- Numbers are integers from `0` to `32767`. Negative numbers are rejected.
- Names use only `a-z` and `_`.

## Performance

Measured on an ARM Neoverse-N1 machine with a release build:

- about 1.2-1.3 µs per built-in gate statement, and about 3.2 µs per user-gate call
- about 745,000 simple statements per second
- a 10-million-line file runs in about 13 s and uses about 243 MiB of memory

The full report, with the method and all results, is in [benchmark.md](benchmark.md).

## How it works

The engine is a line-by-line interpreter built on regular expressions.

1. **Read:** the file is split into lines. Empty lines and comment lines are skipped.
2. **Classify:** each line is lowercased and trimmed, then checked: `gat ...` is a gate definition, `va ...` is a variable definition, `name: value` is a variable change, and anything else is an expression.
3. **Validate:** a regular expression checks the shape of the line (`GAT_CALL`, `VA_C`, `C_GAT`, `CH_VA`). The expressions are compiled once and reused. The same expressions accept an optional `\` comment at the end of the line.
4. **Evaluate:** `eval_arg` evaluates an expression recursively. A value is a number, a variable, a built-in gate call, or a user-defined gate call. Arguments are evaluated first, from the inside out.
5. **User-defined gates:** the call arguments are evaluated, then the parameter names in the gate body are replaced by those values, and the resulting expression is evaluated.
6. **Depth guard:** a counter limits the evaluation depth to 200, so recursive gates produce an error instead of crashing.
7. **Report:** on the first error the engine stops and prints the message with the line number; otherwise it prints the list of `log` values.

## Author

[![Th!rtexe](https://raw.githubusercontent.com/Thirtexe/Rose/main/.github/badges/name.svg)](https://github.com/Thirtexe) [![Website](https://img.shields.io/badge/Website-rose--lang.us.ci-FA003F?logo=googlechrome&logoColor=white&style=flat-square&labelColor=1f2328)](https://rose-lang.us.ci) [![GitHub](https://img.shields.io/badge/GitHub-@Thirtexe-24292f?logo=github&logoColor=white&style=flat-square&labelColor=1f2328)](https://github.com/Thirtexe) [![Instagram](https://img.shields.io/badge/Instagram-Rose%20media-E4405F?logo=instagram&logoColor=white&style=flat-square&labelColor=1f2328)](https://instagram.com/rose.langm) [![Help Center on Telegram](https://img.shields.io/badge/Help%20Center-@Rose__helpcenter__bot-26A5E4?logo=telegram&logoColor=white&style=flat-square&labelColor=1f2328)](https://t.me/Rose_helpcenter_bot) [![Email](https://img.shields.io/badge/Email-Thirtexe@gmail.com-EA4335?logo=gmail&logoColor=white&style=flat-square&labelColor=1f2328)](mailto:Thirtexe@gmail.com)

## AI Usage

The Rose engine, written in Rust, was developed entirely by me. The website, benchmarks, and this README were created with the assistance of AI.

## License

See the `LICENSE` file.
