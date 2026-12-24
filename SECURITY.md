# Security policy

## Reporting a vulnerability

Please do not open a public issue. [Report it privately on GitHub](https://github.com/Cunctae/forma/security/advisories/new) and include the steps or the file that reproduce the problem.

These are always in scope:

- A definition file that puts unintended code into the generated output
- Reading or writing files outside the project or output folder
- Any network access by the compiler
- A file that crashes or hangs the compiler
- A compromised release or dependency

The rules the compiler must follow are in the [security section of the specification](SPEC.md#security).

## Supported versions

There are no releases yet. Until 1.0, only the latest release will receive security fixes.
