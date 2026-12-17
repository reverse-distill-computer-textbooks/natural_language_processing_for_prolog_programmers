# Appendix B. Turn stream input into usable tokens

Original study notes follow the section sequence in the author’s corrected scan.

## B.1 Define the lexical contract

Decide which spaces disappear, which punctuation survives, and what counts as an identifier. Keep offsets if errors must point to the source.

## B.2 Check implementation facilities

Built-in line readers and scanners vary by dialect. Compare their handling of EOF and punctuation before relying on them.

## B.3 Scan by token classes

Read a maximal run of characters from a class, emit a token, and resume from the first remaining character. Always advance or finish.

## B.4 Define numeric boundaries

Differentiate a decimal point from a sentence-ending period using lookahead; tests should include leading signs and a trailing period.

## B.5 Choose lists when input is transient

Character lists can represent uncatalogued strings without turning every word into a durable identifier. Convert only when downstream code needs atom identity.

## B.6 Make the lexer replaceable

Specify input and output with examples so the grammar can be tested with prebuilt tokens independently of stream I/O.

**Self-check.** Where should the distinction between decimal and sentence punctuation be tested? In lexical tests, before grammar rules see the tokens.
