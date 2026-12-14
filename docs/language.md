# Inductor Language Reference

## 1. Lexical structure

- An identifier is a sequence of characters matching the regex `[A-Za-z_][A-Za-z0-9_]*`.
- The token `_` is always the wildcard token. It is never an identifier by itself, even though it matches the identifier pattern. Longer names such as `_x` or `__` are identifiers.
- The full keyword list in Inductor is: `fn`, `if`, `then`, `else`, `match`, `with`, `true`, `false`, `Int`, `Bool`, `Unit`. A keyword takes precedence over the identifier pattern. This ensures that a keyword is never parsed as an identifier.
- Integer literals are one or more ASCII digits with no sign or separators. Leading zeroes are allowed. A `-` before the digits is not part of the integer literal, but the unary minus operator being applied to it. The literal must be in the range `0..=(2^63 - 1)`, otherwise, a lexical error will be reported. The consequence is that the smallest `Int` value cannot be written, because it requires the literal `2^63`, which is out of range.
- The boolean literals are `true` and `false` and the unit literal is `()`.
- Comments are layout and do not affect the program's meaning. They can be:
  - Line comments. They start with `//` and go until the end of line.
  - Block comments. They are delimited by the opening `/*` and closing `*/`. They do not nest.
- Like the comments, whitespace is also layout, and does not affect the program's meaning. Any amount of whitespace or comments can appear between any two tokens, without changing their meaning.
- Punctuation are symbols that define the structure of code. They are: `(`, `)`, `{`, `}`, `,`, `:`, `;`, `=`, `->`, `=>`, `_`. Operators are symbols that define operations. They are: `+`, `-`, `*`, `/`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `||`, `!`. When several punctuation or operator symbols share a prefix, the scanner will take the longest matching punctuation or operator.
- Source code files for Inductor use the `.ind` extension, while the Inductor bytecode files use the `.bind` extension.

## 2. Grammar

```ebnf
Program        ::= Decl* EOF

Decl           ::= "fn" Ident "(" Params? ")" "->" Type "=" Expr ";"
Params         ::= Param ("," Param)* ","?
Param          ::= Ident ":" Type

Type           ::= "Int" | "Bool" | "Unit"
                 | "(" TypeList? ")" "->" Type
TypeList       ::= Type ("," Type)* ","?

Expr           ::= "if" Expr "then" Expr "else" Expr
                 | "match" Expr "with" "{" Arms "}"
                 | LogicOr

LogicOr        ::= LogicAnd ("||" LogicAnd)*
LogicAnd       ::= Equality ("&&" Equality)*
Equality       ::= Relational (("==" | "!=") Relational)*
Relational     ::= Additive (("<" | "<=" | ">" | ">=") Additive)*
Additive       ::= Multiplicative (("+" | "-") Multiplicative)*
Multiplicative ::= Unary (("*" | "/") Unary)*
Unary          ::= ("-" | "!") Unary | Primary

Primary        ::= IntLit
                 | "true" | "false" | "()"
                 | Ident "(" Args? ")"
                 | Ident
                 | "(" Expr ")"

Args           ::= Expr ("," Expr)* ","?

Arms           ::= Arm ("," Arm)* ","?
Arm            ::= Pattern "=>" Expr

Pattern        ::= IntLit | "true" | "false" | "()" | "_" | Ident
```

Ident and IntLit are the identifier and integer literal respectively, as defined in the first section. EOF is the end of input (file).

### Parsing notes

- `if` and `match` are expressions at the lowest precedence. They are accepted directly as call arguments, branches, match arms and scrutinees, but need parentheses when used as the operand of a unary or binary operator (`1 + (if c then 1 else 2)`, not `1 + if c then 1 else 2`).
- Unary `-` and `!` bind tighter than every binary operator, e.g. `-a * b` means `(-a) * b`.
- Binary operators are left-associative: `a - b - c` means `(a - b) - c`. Precedence, tightest first: `*` `/`, then `+` `-`, then `<` `<=` `>` `>=`, then `==` `!=`, then `&&`, then `||`.
- A call is written `f(a, b)`, no other way. `f x` is not a call.
- `()` is the unit value and also the empty parameter list of a function type: `() -> Int` takes no arguments, `(Unit) -> Int` takes one `Unit` argument.
- Trailing commas are allowed in parameter lists, argument lists, type lists and match arms.
- A match arm list must contain at least one arm. `{}` is a parse error.
- Comparison chains parse left-associatively and are rejected by the type checker. `a < b < c` means `(a < b) < c`, and is rejected, because `<` requires both operands to be `Int`, and here one is `Bool` and the other `Int`.

## 3. Types and values

- `Int` is a signed 64-bit integer. Its values are the whole `i64` range.
- `Bool` is exactly `true` or `false`.
- `Unit` has exactly one value, `()`.
- Function types are `(T1, ..., Tn) -> R`, with `n >= 0`. They describe a declaration's signature.
- A function name may only appear as the callee of a call, like `f(1)`. Using a function as an operand or argument is a type error.
- Parameter types and return types are `Int`, `Bool`, or `Unit`. A function type is never valid there. The grammar accepts a function type wherever a `Type` is allowed, but using one as a parameter or return type is a type error, because functions are not values.
- There are no other types, and no type inference. Every parameter and return type is written explicitly. Since types are not even inferred from expressions, binders get their type from the scrutinee, which is checking, not inference.
- Literals are typed by their form: an integer literal is `Int`, `true`/`false` are `Bool`, `()` is `Unit`.

## 4. Typing rules

- Every expression has exactly one type, determined bottom-up from its form and its subexpressions. No type is ever inferred from its surrounding context.
- For operations `+`, `-`, `*` and `/` both operands are `Int`. The result is `Int`.
- For the unary `-` the operand is `Int` and the result is `Int`.
- For operations `&&`, `||` and `!` the operands are `Bool` and the result is `Bool`.
- For operations `==`, or `!=` both operands have the same type, either `Int`, or `Bool`, and the result is `Bool`.
- For operations `<`, `<=`, `>`, `>=` both operands are `Int` and the result is `Bool`.
- For an `if` expression the condition is `Bool`, the result of both branches has the same type `T`.
- For a function call the callee names a top-level function. The argument count equals the parameter count. Each argument's type is the same as its parameter's type. The result has the declared return type.
- For a match expression the scrutinee has a type `T`. Every pattern is compatible with `T`. Every binder is of type `T`. Every arm body's result is of type `U`.
- For a function declaration the body's type is the same as the declared return type.
- Top-level function names are unique. A duplicate is an error.
- Within a function, parameter names are distinct. Duplicate parameters are errors.
- A binder is scoped to its arm and is not visible outside it. Different arms may reuse the same name.
- A parameter or binder may not shadow a top-level function name, and a binder may not shadow a parameter of the same function.

## 5. Evaluation

- Literals evaluate to themselves. A binder evaluates to the value bound to it by the matching pattern.
- Evaluation is strict and left-to-right. Binary operands, call arguments, the `if` condition and the `match` scrutinee are evaluated in that order before the construct uses them. This is observable. When two subexpressions would report a runtime error, the left one reports first.
- `&&` and `||` short-circuit. The right operand is not evaluated when the left decides the result (`false && x`, `true || x`). `x` in this example may contain a division by zero, but will never report a runtime error, since it never gets evaluated.
- `if` evaluates the condition, then exactly one branch.
- `match` evaluates the scrutinee once, then selects the first arm whose pattern matches. No other arm is evaluated.
- Arithmetic is checked: `+`, `-`, `*` and the unary `-` report a runtime error on `i64` overflow. Division truncates toward zero and reports a runtime error on a zero divisor. Division reports a runtime error when the quotient overflows, like dividing the smallest `Int` value by `-1`.
- A function call evaluates the arguments left-to-right, then the body, and the call's value is the result value of the body.
- Recursion has a configurable call-depth limit. Exceeding it is a runtime error, not a host stack overflow.
- `==`, `!=`, `<`, `<=`, `>`, `>=` compare values and produce a `Bool`.

## 6. Patterns and exhaustiveness

- The possible pattern forms are: integer literals, `true`, `false`, `()`, the wildcard `_`, and binder names.
- An integer literal pattern requires `Int`, `true`/`false` require `Bool`, `()` requires `Unit`, and the wildcard `_` and binders are compatible with any type.
- An integer literal matches the pattern when the scrutinee equals that value, `true`/`false`/`()` match their own value, the wildcard `_` matches every value, a binder matches every value and binds the scrutinee to its name, which is what that arm's body sees.
- A binder has the scrutinee's type. Because patterns are atomic in this language (they cannot contain patterns in themselves), a pattern contains at most one binder.
- Arms are tried in order and the first matching one gets selected.
- Exhaustiveness is achieved in the following way, by scrutinee type:
  - `Bool`: `true` and `false` must both appear, or the wildcard `_`/binder must be present.
  - `Unit`: `()` or the wildcard `_`/binder must be present.
  - `Int`: the wildcard `_` or a binder is required, because the domain is too large to exhaust by values.
- A match that does not cover every value of the scrutinee type (is non-exhaustive) is rejected at compile time.
- An arm after a catch-all wildcard `_`/binder can never run, because of the rules above. General redundancy detection (duplicate literal patterns) is out of scope. Unreachable arms generate warnings, not errors.

## 7. Entry point

- A program must define exactly one `main` function. Zero or more than one is an error.
- `main` takes no parameters.
- `main` returns `Int`, `Bool`, or `Unit`. Any other return type is an error.
- Execution starts by calling `main` once with no arguments. The program ends when it returns.
- The program's only observable output is the value `main` returns. `Int` prints as a decimal number, `Bool` as `true`/`false`, `Unit` as `()`.
- There are no input or output builtins. A program cannot print or read anything itself.
- Otherwise `main` is an ordinary function: it may be called, and it may recurse.

## 8. Diagnostics

- A diagnostic has a severity (`error` or `warning`), a code identifying its kind, a human-readable message, a source span and optional notes.
- Errors prevent the requested work (no bytecode translation, no execution) and the process exits with code 1. Warnings are reported and the work continues, like with unreachable arms.
- A span is a range of bytes into the source. The CLI renders it as `file:line:column` plus the offending line with a marker. Runtime and bytecode diagnostics carry a span only when debug information provides one.
- Categories are: lexical, parse, name, type, match, bytecode, runtime. Each rejection in sections 1-7 falls into one of them.
- Runtime errors are typed values returned by the VM, not panics. Division by zero, integer overflow, and call-depth exceeded are all values which the runtime returns to the caller, because they are triggered by expected errors that the user can make. They are not unexpected erroneous states. Corrupt or hand-built bytecode is handled by runtime error reports.
- The message text is not part of the language contract. The code and the category are. Tests will assert those and the span, not the wording.
- Diagnostics are written to stderr.

## 9. Command-line usage

- The interface consists of one command, `inductor`, with four subcommands: `check <file.ind>`, `build <file.ind> [-o <file.bind>]`, `run <file.ind | file.bind>`, `disasm <file.bind>`.
- `check`: parse and type-check only. There is no output to stdout on success. Diagnostics are reported on failure.
- `build`: compile to bytecode. The default output is the source stem with the `.bind` extension. It is written atomically (into a temporary file, then renamed). There is no output to stdout on success.
- `run`: for `.ind`, it is compiled in memory and executed; for `.bind`, decoded, validated, then executed. `main`'s result is printed to stdout. Runtime errors are printed to stderr. It accepts `--max-depth <n>` (default `n` is 1000, and `n >= 1`, otherwise a usage error is reported), setting the maximum depth of recursive calls. Exceeding the max depth is the runtime error defined in section 5. It also accepts `--trace`, which writes the instruction pointer, the current instruction and the top of the stack to stderr, leaving stdout unchanged.
- `disasm`: print the listing defined in the bytecode document to stdout.
- `--help` and `--version`: print the help and version text to stdout.
- Exit codes are:
  - `0`: success
  - `1`: compile or runtime error
  - `2`: command-line usage error (unknown command, missing file, a bad flag, or an invalid `--max-depth` value)
