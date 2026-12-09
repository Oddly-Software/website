+++
title = "What's next"
kind = "Roadmap"
tagline = "The models still to come, and what each one will test."
status = "Planned"
order = 3
+++
The next targets are taken one at a time, in this order. None is optimised yet.

## Strata comparison

Before the next model, every model both engines can run, including Qwen 4 35B-A3B, is compared with the Strata engine on the same B580.

## Gemma 4 12B

Google's 12B model, tested with two files that share a shape but use different number formats. An early check found its small helper model doubles answer speed (94 against 45 tokens per second) with no loss of accuracy.

## Gemma 4 26B-A4B

At 12.91 GB the file alone is slightly bigger than the card's memory, and the desktop uses the card too, so some of it has to stay in main memory. The first job is finding the best split, then comparing with a smaller version that fits completely.

## Qwen 3.8 27B

A hybrid model that mixes attention with state-space layers, which use operations the earlier models do not. The first job is checking that the card supports them.

Three more models, LFM2.5 24B-A2B, Ternary Bonsai 2.5 27B and MiniCPM5 15B-A2.5B, had a first look on 7 December 2026 and wait their turn.
