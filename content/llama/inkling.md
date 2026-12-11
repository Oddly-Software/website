+++
title = "Inkling 2 Mini"
kind = "Model"
tagline = "The first target: a mixture-of-experts model squeezed into 9 GB, now running fully on the card."
status = "Optimised, accepted 3 December 2026"
order = 1
+++
Inkling 2 Mini is a mixture-of-experts model: 128 small expert networks, of which 8 answer each word. The file we run is 9.14 GB, packed with several very compact number formats, which made it a good first test of how well the card handles unusual formats.

## What changed

- **Attention moved to the card.** At the start, the attention part of every layer quietly ran on the processor. Two small additions moved it onto the card. Over eight alternating sessions, reading a prompt got 35.9% faster and writing answers 25.1% faster.
- **Answer speed.** Writing 256 words in a row averaged 16.14 tokens per second with the changes, against 12.85 without them, 25.6% faster.
- **Memory.** A 64K-token context fits, peaking at 11,984 MiB of the card's 12 GB.

## Checked, and not adopted

Some ideas were measured and turned down because the evidence did not support them. A faster maths tile was up to 1.7% quicker on its own but made no difference across the whole model, so the old one stays. A small draft model that guesses ahead was right 43% of the time but made answers 11% slower overall, so it is not used.

## Stability and accuracy

A one-hour soak ran 36 of 36 passes with no graphics resets or hangs. Answers were compared against the processor-only reference in every precision tested, and all passed the accuracy limits.

Since 9 December 2026, the best local candidate for everyday use is Caveling 2 Mini, a version of Inkling retrained to think less before answering, on the same code. Since 11 December it runs with its own faster settings: about 24% faster prompt reading and about 50% faster answers (25 tokens per second), with the same answers. Everyday work runs on Claude Opus 5.5 until a local model is good enough.
