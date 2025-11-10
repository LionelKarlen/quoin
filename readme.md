# Quoin
> Quickly type custom characters

## Features at a glance
- Dictionary file contains a list of `key->value` pairs for unicode strings
- Open the program (ideally through a hotkey in your window manager)
- Enter a (partial) `key`
- The resulting `value` is typed into the window that last had focus

## Example Configuration
The dictionary file is located under `.config/quoin/dict.txt`
```
a->b
b->c
asdf->jkl;
z.->ż
```
When `a` is typed into the input, the program outputs `b`. This works with any character or string defined in the dictionary file.
