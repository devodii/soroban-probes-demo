# Soroban probes demo

A small vault contract that shows what [soroban-audit-probes](https://github.com/devodii/soroban-audit-probes) does in a pull request.

`main` has authorisation on every write and passes. The open pull request adds a `quick_deposit` that forgets to check the caller, and the probes flag it.
