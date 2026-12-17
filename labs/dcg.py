"""A deterministic position-threaded grammar for two-token sentences."""
import itertools
import sys

NOUN = {"tile": "sg", "tiles": "pl"}
VERB = {"shifts": "sg", "shift": "pl"}


def word(tokens, start, lexicon):
    if start >= len(tokens) or tokens[start] not in lexicon:
        return None
    return lexicon[tokens[start]], start + 1


def sentence(tokens, start):
    noun = word(tokens, start, NOUN)
    if noun is None:
        return None
    number, middle = noun
    verb = word(tokens, middle, VERB)
    if verb is None or verb[0] != number:
        return None
    return verb[1]


def accepts(tokens):
    return sentence(tokens, 0) == len(tokens)


if __name__ == "__main__":
    if "--test" in sys.argv:
        cases = 0
        for n in range(5):
            for tokens in itertools.product(("tile", "tiles", "shift", "shifts", "?"), repeat=n):
                assert accepts(tokens) == (tokens in (("tile", "shifts"), ("tiles", "shift")))
                cases += 1
        assert sentence(("?", "tile", "shifts", "?"), 1) == 3
        print(f"passed {cases} oracle cases and offset check")
    else:
        for line in ("tile shifts", "tiles shift", "tile shift", "tiles shift ?"):
            print(f"{line}: {int(accepts(line.split()))}")
