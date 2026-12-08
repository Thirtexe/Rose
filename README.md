# Rose <img width="27" height="27" alt="rose-logo-square" src="https://github.com/user-attachments/assets/78a78123-dc81-4182-8070-929d1b7973b9" />


**Rose** is a programming language for working with logic gates, and this repository contains its engine: a fast, line-by-line interpreter written in Rust.

Rose has three building blocks: built-in gates, variables, and user-defined gates. It has no conditions and no loops, so programs stay short and easy to read.

```
gat half_sum(a, b): xor(a, b)
gat half_carry(a, b): and(a, b)

va x: 1
va y: 1

log(half_sum(x, y))
log(half_carry(x, y))
```

```
output:
[0, 1]
```

## Contents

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
- [How it works](#how-it-works)
- [Author](#author)

## Features

- 8 built-in gates: `and`, `or`, `not`, `nand`, `nor`, `xor`, `xnor`, `log`
- Variables with `va`
- User-defined gates with parameters using `gat`
- Gates can be nested and can call other gates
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
git clone <repo-url>
cd <repo-folder>
cargo build --release
```

The binary is created in `target/release/` and is named after the package in `Cargo.toml`. This README calls it `rose`.

## Usage

```bash
Rose <FILE> [--json]
```

| Argument | Description |
|---|---|
| `FILE` | Path to the Rose program. The extension must be `.roz` or `.txt`. |
| `--json` | Print the result as JSON instead of plain text. |
| `-h`, `--help` | Show help. |
| `-V`, `--version` | Show the version. |

Example:

```bash
rose half_adder.roz
rose half_adder.roz --json
```

The exit code is `0` when the program finishes without errors and `1` when a Rose error stops it.

## Language tutorial

### Programs and comments

A Rose program is a text file. Each line is one statement.

- Empty lines (and lines with only spaces) are ignored.
- A line that starts with `/` is a comment. A comment must be on its own line; it cannot follow a statement.
- Spaces at the start and end of a line are ignored.
- Uppercase and lowercase are the same: `AND(1, 1)` and `and(1, 1)` are identical.
- Do not put a space between a name and its parenthesis: `and(1, 0)` is correct, `and (1, 0)` is an error.
- Spaces after commas are allowed: `and(1, 0)` and `and(1,0)` are both correct.
- The program runs line by line and **stops at the first error**. Remaining lines do not run. Outputs recorded before the error are kept.

```
/ this is a comment
log(1)
```

### Values

A logic value is `0` (false) or `1` (true).

In gates, any number greater than `1` is treated as `1`:

```
log(5)       / outputs 1
and(5, 3)    / evaluates to 1
```

Numbers must be integers from `0` to `32767`. Negative numbers and decimals are not supported.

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
/ computed, nothing is added to the output
and(1, 1)

/ 1 is added to the output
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

Rules:

- The value is computed when the variable is defined, then stored.
- A variable cannot be changed. Defining the same name again is an error.
- A variable must be defined before it is used.
- Before the colon: no space or one space. After the colon: any number of spaces.

```
va x: 1       / correct
va x : 1      / correct
va x:   1     / correct
va x  : 1     / error: two spaces before the colon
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
- A gate can have zero parameters:

  ```
  gat one(): 1
  log(one())
  ```

- No space between the gate name and the parenthesis: `gat f(a): ...`
- Between `)` and the colon: no space or one space. After the colon: any number of spaces.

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

| Kind | Allowed characters | Valid examples | Invalid examples |
|---|---|---|---|
| Variable | `a-z`, `0-9`, `_` (not starting with a digit) | `x`, `_x`, `x2`, `my_var_1` | `2x` |
| Gate and parameter | `a-z` and `_` only (no digits) | `my_gate`, `full_sum` | `gate1`, `nand2` |

Reserved names cannot be used as gate names or parameter names: `and`, `or`, `not`, `nand`, `nor`, `xor`, `xnor`, `log`, and the name of any gate you already created. `gat` and `va` are keywords. It is also best not to use reserved names for variables.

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
| `g needs 2 argument(s), got 1 -> give 'g' 2 argument(s)` | Wrong number of inputs. |
| `Variable 'x' already exists -> use another name` | The variable was already defined. |
| `You can't recreate the gates` | The gate already exists, or its name is a built-in gate. |
| `'g' can't have parameter named 'a' (reserved) -> use another name` | The parameter name is reserved. |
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
| Digit in a gate or parameter name | `gat g1(a): a` | `Invalid Gate creation` |
| Using a variable before defining it | `log(x)` then `va x: 1` | `Unknown name: x` |
| Defining a variable twice | `va x: 1` then `va x: 0` | `Variable 'x' already exists` |
| Wrong number of inputs | `and(1)` or `not(1, 0)` | `... needs N argument(s) ...` |
| Two spaces before the colon | `va x  : 1` | `Unknown va creation syntax` |
| Comment after a statement | `log(1) / note` | `Unknown gate call syntax` |

## Example programs

### Half adder

```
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
/ xor = (a or b) and not (a and b)
gat my_xor(a, b): and(or(a, b), not(and(a, b)))
log(my_xor(0, 0))
log(my_xor(0, 1))
log(my_xor(1, 0))
log(my_xor(1, 1))
```

Output: `[0, 1, 1, 0]`

## Limitations

- No conditions and no loops.
- One line is one statement. Multi-line statements do not exist.
- Comments must be on their own line.
- The body of a user-defined gate is a single expression.
- A gate cannot call itself, even indirectly through other gates. Since Rose has no condition to stop it, it would never end. When the evaluation depth passes 200, the engine stops with `Code gets too deep`. Deeply nested expressions count toward the same limit.
- A variable's value never changes after it is defined.
- Numbers are integers from `0` to `32767`.

## How it works

The engine is a line-by-line interpreter built on regular expressions.

1. **Read:** the file is split into lines. Empty lines and comment lines are skipped.
2. **Classify:** each line is lowercased and trimmed, then checked: `gat ...` is a gate definition, `va ...` is a variable definition, and anything else is an expression.
3. **Validate:** a regular expression checks the shape of the line (`GAT_CALL`, `VA_C`, `C_GAT`). The expressions are compiled once and reused.
4. **Evaluate:** `eval_arg` evaluates an expression recursively. A value is a number, a variable, a built-in gate call, or a user-defined gate call. Arguments are evaluated first, from the inside out.
5. **User-defined gates:** the call arguments are evaluated, then the parameter names in the gate body are replaced by those values, and the resulting expression is evaluated.
6. **Depth guard:** a counter limits the evaluation depth to 200, so recursive gates produce an error instead of crashing.
7. **Report:** on the first error the engine stops and prints the message with the line number; otherwise it prints the list of `log` values.

## Author

**Th!rtexe**

- GitHub / Telegram: [@Thirtexe](https://github.com/Thirtexe)
- Email: Thirtexe@gmail.com

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
