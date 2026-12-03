# Test layout

Use the same directories and test directives as upstream Miri.

| Directory | Expected result |
| --- | --- |
| `pass/` | Program exits successfully. |
| `pass-dep/` | Program succeeds and uses a Miri test dependency. |
| `panic/` | Program panics. |
| `fail/` and `fail-dep/` | Miri reports the expected diagnostic. |

Keep diagnostic snapshots alongside the Rust source. Put shared helpers under
`utils/`. The runner discovers test files when they are added.
