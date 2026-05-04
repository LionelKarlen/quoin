# Quoin
> Quickly type custom characters

## Features at a glance
- Dictionary file contains a list of `key;value` pairs for Unicode strings
- Run the program (ideally through a hotkey in your text editor)
- Enter a `key` and select it
- The resulting `value` should be set to replace the `key`

## Example Configuration
The dictionary file is located under `~/.config/quoin/dict.txt`
```
a;b
b;c
asdf;jklp
.z;ż
```
When `a` is typed into the input, the program outputs `b`. Please note that the delimiter `;` cannot be used in a string.

## Command reference
```bash
Usage: quoin [OPTIONS] <COMMAND>

Commands:
  init   Initialise an empty dictionary file. If a dict argument is passed, the file will be created there
  stdio  Read key from Stdin, and output to Stdout. Expects only one key to be looked up
  help   Print this message or the help of the given subcommand(s)

Options:
  -d, --dict <FILE>  Specify dictionary path. If not specified, uses ~/.config/quoin/dict.txt
  -h, --help         Print help
  -V, --version      Print version
```
