# Start here

An independent guide to Michael A. Covington’s *Natural Language Processing for Prolog Programmers*, Prentice Hall, ©1994, ISBN 9780136292135. The outer structure follows the [publisher’s first-edition catalog](https://www.informit.com/store/natural-language-processing-for-prolog-programmers-9780136292135); detailed section order follows the [author’s corrected scan](https://www.covingtoninnovations.com/books/NLPPP.pdf). Notes, examples, and lab code are original.

## An input remainder is part of the result

A parser that accepts a prefix has not necessarily accepted a sentence. Thread the current token position from one grammar goal to the next and require exhaustion at the top level. A feature such as number must travel separately from this input position.

![Grammar goals consume tokens left to right while sharing a number feature](../assets/dcg.svg)

## Agreement lab

Trace subject–verb agreement while both grammar goals pass the remaining input forward. The Python and Rust ports use positions in a fixed token array; the Prolog illustration uses a definite-clause grammar.

- [Python implementation](../labs/dcg.py)
- [Rust implementation](../labs/dcg.rs)
- [Lab instructions](../labs/README.md)
