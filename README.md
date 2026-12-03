# Miri tests

A framework for running supplemental tests with an upstream Miri checkout.
GitHub Actions uses the upstream revision pinned in `.github/workflows/ci.yml`.

With the Miri checkout and its toolchain configured, run from this repository:

```sh
python3 ci/run.py ../miri
```

The runner hands the tests to Miri's `./miri test`. An empty suite reports
that there are no tests to run and exits successfully. See [the tests
directory](tests/README.md) for where to put future cases.
