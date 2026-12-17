# Appendix A. Prolog as a language implementation tool

Original study notes follow the section sequence in the author’s corrected scan.

## A.1 Move past first examples

Predict both logical answers and execution order; a correct declarative relation can still diverge in a particular mode.

## A.2 Use term kinds deliberately

Keep text, identifiers, and structured relations distinct.

### A.2.1 Recognize terms

Atoms, numbers, variables, and compounds have different unification behavior.

### A.2.2 Think about atom identity

Repeated identifiers share logical identity; don't assume every runtime stores atoms identically or interns arbitrary input safely.

### A.2.3 Use functor and arity

edge(a,b) has functor edge and arity two. A quoted atom containing its printed spelling is not the same term.

### A.2.4 Distinguish structure from layout

Compound labels and argument references matter to the program; byte layout and storage vary by engine.

### A.2.5 Decompose lists uniformly

Match head and tail with [H

### A.2.6 Account for list cells

Copying a prefix creates cells; sharing an unchanged suffix does not logically require copying it.

### A.2.7 Check string conventions

Double-quoted text may produce a distinct type or character codes depending on dialect settings.

### A.2.8 Handle character sequences explicitly

Choose character atoms or integer codes and convert consistently at the I/O boundary.

## A.3 Read syntax as terms

Inspect canonical output when surface notation hides term structure.

### A.3.1 Understand operators as notation

An infix operation may be a compound term, not executed arithmetic.

### A.3.2 Do not treat hyphens as ordinary letters

Quote identifiers containing a hyphen if you need a single atom rather than a minus term.

### A.3.3 Use grouping and argument notation carefully

Parentheses may group expressions or enclose a functor's argument list; inspect the resulting term.

### A.3.4 Locate the comma's nesting level

A comma can separate arguments, list elements, or conjuncts. Moving parentheses can change executable control.

### A.3.5 Use operator declarations sparingly

Document precedence and associativity. Use ordinary functor notation in interface examples that should be portable.

## A.4 Track variable identities

Unification combines compatible constraints and may bind both sides.

### A.4.1 Distinguish named and anonymous variables

Two occurrences of a named variable in a clause share its binding; two underscores do not.

### A.4.2 Test unification cases

f(X,X) matches f(a,a) but not f(a,b). Explicitly check whether a dialect permits cyclic terms.

## A.5 Read goals operationally as well

Record the goal selected, clause alternatives, and which bindings survive failure.

### A.5.1 Separate facts, rules, and queries

A rule body supplies conditions for proving its head; a caller asks the engine to establish a goal.

### A.5.2 Understand left-to-right selection

The usual Prolog traversal tries goals and clauses in order. Putting an unbounded generator before a filter can change termination.

### A.5.3 Trace alternative proofs

On failure an earlier choice point can produce another binding. Side effects are not necessarily undone.

### A.5.4 Ground negative goals first

Failure to prove p(X) is not an enumerator for all X with not-p.

### A.5.5 Measure what a cut prunes

Check successful answer sets before and after adding a cut; it can silently discard valid alternatives.

### A.5.6 Know where a disjunction branches

Parenthesize alternatives so the common constraints actually apply to each branch.

### A.5.7 Prefer explicit control for examples

Name helper relations rather than relying on obscure, dialect-specific control forms.

### A.5.8 Make database mutation visible

If assertions or retractions are needed, isolate them from relations whose callers expect pure backtracking.

### A.5.9 Declare mutable predicates

Declare the predicates with the intended arity and follow the implementation's rules for dynamic updates.

## A.6 Separate term I/O from character I/O

A complete Prolog term reader is not a substitute for an English tokenizer.

### A.6.1 Use the reader for term syntax

Know whether the input needs a term terminator and how EOF is represented.

### A.6.2 Choose display or round-trip writing

Readable rendering and canonical reconstruction have different goals; test quotes and operators explicitly.

### A.6.3 Handle EOF independently of characters

A sentinel is not a letter; test an empty stream and a final line with no newline.

### A.6.4 Scope open streams

Close streams on success and error; pass streams explicitly rather than relying on global defaults.

## A.7 Express traversal around a stopping condition

For each repetition idiom, identify state, progress, and termination.

### A.7.1 Guard repeat loops

An unconditional repeat needs a deliberate exit. Ensure persistent EOF cannot cause an endless loop.

### A.7.2 State a decreasing measure

Recursion over the tail of a finite list terminates in the forward mode; a generator can behave differently.

### A.7.3 Define a traversal for empty and nonempty lists

Give the empty case first; decide whether a per-item failure should stop or skip.

### A.7.4 Recurse on structure arguments

Traverse compound children by position; define behavior for atoms and variables before descent.

### A.7.5 Know the array emulation cost

A compound term can provide positional lookup; distinguish accessing an argument from destructive changes or constructing a replacement.

## A.8 Optimize measured bottlenecks

Check allocations and search branching separately.

### A.8.1 Expose tail calls where possible

An accumulator puts the recursive call last, but outstanding alternatives can still retain state.

### A.8.2 Make dispatch indexes useful

Choose a useful argument order for common calls, without assuming identical indexing across dialects.

### A.8.3 Use unification to construct results

An open result term can be filled during traversal rather than rebuilt by projection and copying.

### A.8.4 Avoid unnecessary list construction

Thread a difference-list tail for concatenation when its calling modes are controlled.

## A.9 Make relation contracts readable

Maintainability requires making operational assumptions visible.

### A.9.1 Document argument modes

Explain what is expected bound, whether multiple answers are possible, and how failure is signaled.

### A.9.2 Keep argument order consistent

Choose an order that serves dominant calls and visible data flow, not merely a naming convention.

**Self-check.** Why does the order of goals matter in a correct relation? Depth-first search can diverge before it reaches a finite answer.
