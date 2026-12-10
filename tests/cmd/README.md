# The transcript cases

Each `<verb>/<case>.md` is one case: a transcript of commands and what a
script sees, checked by `trycmd` on every `cargo test` (`tests/cmd.rs`).
A script sees JSON, since the output is not a terminal.

A case is a Markdown file with one or more ```` ```console ```` blocks:

```console
$ shottie check settings
? 1
{
  "ok": false,
  ...
}
```

- `$ …` runs a command; the lines after it are what it prints.
- `? N` is the exit code; without it, the command must succeed.
- `[CWD]` is the case's temp folder. `[..]` matches anything on a line,
  `...` on its own line matches any lines. Use them only where a change
  would not matter to a person or a script.
- Every case needs a `<case>.out/` beside it, so its commands run in a
  temp folder of their own, never in the repository. The temp folder
  starts as a copy of `<case>.in/`, when there is one. Each file in
  `<case>.out/` must equal the file of the same name in the temp folder
  once the case has run. An empty folder holds a `.keep`.

Commands are not run by a shell: no `>`, `|`, `cd` or `&&`, and `shottie`
is the only command a case runs.

To write a new case, put its commands down with no output, run
`TRYCMD=overwrite cargo test --test cmd`, then read every captured line
against the page or spec the case pins before keeping it.
