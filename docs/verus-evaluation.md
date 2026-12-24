# Verus Formal Verification Evaluation

## Decision

GO for selective formal verification of security-critical,
pure Rust policy and state-transition logic.

NO-GO for attempting to formally verify the entire Forge
application at this stage.

Verus is a verification toolchain, not a runtime dependency.

## Pinned environment

| Component | Version |
|---|---|
| Verus | 0.2026.12.20.7c69201 |
| Verus Rust toolchain | 1.100.1 |
| Forge application Rust | 1.98.1 |
| Platform | Ubuntu 24.04 x86-64 |

The Verus environment runs independently inside Dagger.
The Verus release archive is checked against a pinned SHA-256
digest before installation.

All four Dagger Verus invocations use --no-cheating.

## Evaluation results

The evaluation established:

- Verus installs and runs in the development environment.
- The Rust application toolchain remains unchanged.
- A valid mathematical specification verifies.
- An intentionally false assertion is rejected.
- The tool-authorization policy verifies successfully.
- An intentionally weakened authorization implementation
  violates its postcondition and is rejected.
- Dagger detects verification failures.
- The complete Dagger pipeline passes with Verus enabled.

The initial authorization model contains:

- Reader: read-only access.
- Contributor: read and write access.
- Administrator: read, write and command execution.
- Unknown tools: denied.
- Exhausted execution budget: always denied.

The executable authorization function is verified against
its mathematical specification for every input represented
by the model's types.

## Security guarantees and limitations

### What Verus provides

For code explicitly included in verification, successful
verification establishes memory safety, freedom from
undefined behavior, panic freedom modulo resource exhaustion,
and conformance to the declared specification.

The strength of these guarantees depends on the correctness
of the specification and the trusted verification setup.

### What Verus does not establish

- Whether the specification expresses the intended security
  policy.
- Correctness of code that has not been verified.
- Performance or absence of resource exhaustion.
- Termination of executable code.
- Correct behavior of external systems or unverified code.
- Correctness of the real tool execution boundary merely
  because an abstract policy model has been verified.

The current tool-policy proof is an isolated verification
model. It is not yet connected to Forge's production
tool-call authorization or execution path.

### No-cheating mode

All CI verification must use --no-cheating.

This rejects mechanisms such as assume, admit,
external_body and unverified specification assumptions,
unless explicitly permitted in trusted code.

No-cheating does not establish that a specification is
correct. Specifications, trusted boundaries and verification
configuration still require review.

Do not introduce trusted exceptions without documenting
their justification and scope.

## Engineering and maintenance costs

Verus requires:

- A separately pinned compiler and verification toolchain.
- Compatibility maintenance when upgrading Verus.
- Explicit specifications, preconditions and postconditions.
- Proof maintenance when implementation or specifications
  change.
- Debugging failed verification conditions and SMT solver
  limitations.

The solver may fail to prove a true property. A verification
failure therefore requires investigation rather than
automatically implying an implementation defect.

Verus supports a subset of Rust and remains under active
development. Unsupported language features and dependencies
limit where it can be applied.

The initial cold Dagger verification setup took approximately
50 seconds on the development machine. Subsequent cached
verification runs were substantially faster. CI performance
may differ depending on cache availability.

## Recommended adoption boundaries

Prioritize:

1. Tool authorization and permission policies.
2. Workspace path and resource-access policies.
3. Agent state transitions and invariants.
4. Execution budgets and accounting.
5. Pure validation and decision logic.

Keep networking, asynchronous orchestration, filesystem
operations and process execution behind carefully reviewed
runtime boundaries, with ordinary Rust tests and operating
system security controls.

Where practical, incrementally integrate verified logic into
the application rather than maintaining permanently
disconnected verification models.

## CI requirements

The Dagger Verus check must:

1. Run the valid smoke proof with --no-cheating.
2. Verify the tool-authorization policy with --no-cheating.
3. Mutate a temporary copy of the policy and verify that
   Verus rejects the mutation with a postcondition failure.
4. Run the deliberately invalid assertion and confirm that
   Verus rejects it.

A failed verification or an unexpected successful negative
test must fail Dagger CI.
