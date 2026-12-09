+++
title = "Mellum 2.1"
kind = "Model"
tagline = "The second target: JetBrains' 12B coding model, tuned for everyday programming work."
status = "Optimised, accepted 7 December 2026"
order = 2
+++
Mellum 2.1 12B-A2.5B is a coding model from JetBrains. It has 12.2 billion parameters in 64 experts, of which about 2.5 billion are used for each word, so it answers quickly for its size. Coding work matters most for this model.

## Where it started

The first measurement, on 4 December 2026, already ran entirely on the card and within the accuracy limits: about 1,370 tokens per second reading a prompt and 86 writing an answer.

## What it runs now

- A 8.96 GB file in a slightly higher-quality format (Q5_K_S), with its experts read through a faster grouped path.
- A small helper model that guesses the next few words ahead, which the main model then checks, so correct guesses come out almost for free.
- A 64K-token context, with the conversation memory stored at 8 bits since 8 December 2026 to leave more room on the card.

After acceptance, the owner's own day-to-day coding test in two coding assistants followed as extra evidence.
