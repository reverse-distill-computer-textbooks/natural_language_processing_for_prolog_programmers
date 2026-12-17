# Agreement with a threaded remainder

A noun consumes one token and binds grammatical number. The verb begins where the noun stopped and must have the same number. A rule can succeed with a nonempty remainder; the top-level recognizer requires complete consumption.

Python and Rust represent the remainder by a position in an immutable token sequence. Prolog's DCG supplies two implicit list arguments per grammar nonterminal: one for input and one for the unconsumed suffix. The intermediate suffix is shared between the two calls. This lab implements only a deterministic ground-token recognizer, not general relational Prolog or backtracking.

```sh
python3 labs/dcg.py
python3 labs/dcg.py --test
rustc --edition=2021 labs/dcg.rs -o /tmp/dcg
/tmp/dcg
/tmp/dcg --test
```

The test enumerates every stream of length zero through four over the five-token alphabet, comparing against an independent two-sentence whitelist. A separate offset check verifies composition with a surrounding rule.

Optional Prolog: consult `labs/dcg.pl` and query `phrase(sentence, [tiles, shift, '?'], Rest).` This binds `Rest = ['?']`; the two-argument query on the same input fails because it requires an empty remainder. The Prolog file is a parallel illustration, not a requirement for the paired tests.
