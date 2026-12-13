+++
title = "Oddly llama"
kind = "Research"
tagline = "Making local AI models run fast and accurately on one Intel Arc B580 graphics card."
status = "In progress"
order = 1
+++
Oddly llama is the studio's own copy of [llama.cpp](https://github.com/ggml-org/llama.cpp), the open-source program that runs AI language models on your own computer. We tune it for one affordable graphics card, the Intel Arc B580 with 12 GB of memory, so that capable models run on a home desktop instead of a rented server.

## The machine

Everything is measured on one ordinary desktop: an Intel Arc B580 12 GB (which also drives the screen), a Ryzen 5 2600 processor and 16 GB of memory, running Debian 13. The card is driven through Intel's SYCL and Level Zero, with no NVIDIA software involved.

## How we work

- **One model at a time.** Each differently shaped model is its own target. It is "Not yet optimised" until its work is measured and accepted.
- **Correct before fast.** Every change is checked against the answers the processor alone gives, within fixed accuracy limits, before any speed is counted.
- **Fair timing.** Speed is measured in alternating on and off sessions, and every session is reported, including the slow ones.
- **Off by default.** Every new behaviour has its own switch, so the normal paths keep working.
- **Staying current.** After each target is accepted, the latest llama.cpp changes are brought in and every optimised model is checked again.

## Targets

| Order | Model | Status |
|---|---|---|
| 1 | Inkling 2 Mini | Optimised, accepted 3 December 2026 |
| 2 | Mellum 2.1 12B-A2.5B | Optimised, accepted 7 December 2026 |
| 3 | Gemma 4 12B | Not yet optimised |
| 4 | Gemma 4 26B-A4B | Not yet optimised |
| 5 | Qwen 3.8 27B | Not yet optimised |

Before Gemma 4 12B comes a side-by-side comparison with another engine, Strata, on the same card.

## What we changed

Our own work on the card code, in short:

- Inkling's attention now runs on the card, which made prompt reading 35.9% faster and writing 25.1% faster.
- Ternary Bonsai writes answers about 3.6 times faster after its 2-bit weights were reordered.
- Answers now repeat exactly from run to run, at no speed cost.
- Caveling 2 Mini answers about 50% faster by replaying the card's recorded work for each word, and reads prompts about 24% faster.
- The same replay makes Qwen 3.6 and Qwen 4 answer about 8% faster; on the other models it did not help.
- Smaller files leave more of the big models on the card: Gemma 4 26B answers about 27% faster and Qwen 3.6 about 8%, both checked for accuracy before switching.
- Several ideas, such as a draft model for Inkling and a larger maths tile, were measured and kept off because they did not help.

[See every change in a table](/llama/changes), with the numbers and the ideas we put aside.

## Benchmarks

[![Oddly llama: A.I Model Benchmarks. Open the results for every model we have run on the card.](/static/site/benchmarks/benchmarks.webp)](/llama/benchmarks)

Speed and accuracy for every model we have run on the card, with the best in each category.
