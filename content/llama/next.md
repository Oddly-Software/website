+++
title = "What's next"
kind = "Roadmap"
tagline = "The whole plan for Oddly llama: what is done, what comes next, and what waits."
status = "Updated 12 December 2026"
order = 5
+++
The plan is simple: make one model run as fast and as accurately as the Arc B580 allows, then take the next. Each part is in the order the work happened or will happen. Dates are 2026, in Australian Western time.

## Done

### Inkling 2 Mini
*Accepted 3 December*

The first and hardest target, finished before any other model was touched. Attention moved from the processor to the card (prompt reading 36% faster, answers 25% faster), the longest chat grew from 8K to 64K, a crash at 16K was fixed, and the result passed a 60-minute stability run with no card reset. Several clever ideas were tried and closed with evidence rather than kept: they did not help the whole model.

### Mellum 2.1 12B-A2.5B
*Accepted 7 December*

A coding model, tuned in nine steps: faster expert maths, a 64K window, a better file, and a small helper model that guesses ahead. The server and Inkling were re-checked afterwards.

### Four llama.cpp updates
*Done by 9 December*

Each time upstream moved on, we brought its changes in and re-checked Inkling before carrying on. The fourth took 35 of 58 changes, including two fixes for big models. Upstream's rewrite of the card's fast maths was held back for a fair head-to-head, done on 11 December.

### Strata comparison
*Done 8 December*

Compared with the Strata engine on the same card. Ours was faster on Inkling (17.7 against 15.0 tokens per second).

### Every model that fits the card
*Done 8 December*

One unattended night, every model that fits was run once, even if it failed. Most were fast, but seven of nine missed the accuracy limits. Each problem became a review item, and most of the gap turned out to be models magnifying rounding rather than the card being wrong.

### Code review items U1 to U7
*Done 8 to 9 December*

Four new switches fixed a crash, made answers repeat exactly, made Ternary Bonsai write 3.6 times faster, and made compressed chat memory faster than full-size on long chats.

### Caveling 2 Mini
*Done 9 December*

Inkling retrained to think less: same accuracy and speed, about a third less thinking, and 470 MiB less card memory. It is now the everyday Inkling file.

### Models bigger than the card
*Done 10 December*

A copy crash was fixed, and upstream's expert cache now lets Gemma 4 26B, Qwen 4 35B, Qwen 3.6 35B and MiniCPM-V 4.7 35B run at 30 to 39 tokens per second on the 12 GB card. Everyday settings are chosen for each. [Read the dev log post](/devlog/models-bigger-than-the-card).

### Strata and Adamant study
*Done 10 December*

Two other engines' ways of handling big models were read and measured on this machine. Our cache already hits 98.4% of the time, within one point of the best possible, so we kept our design.

### Fast-maths rewrite head-to-head
*Done 11 December*

Upstream's rewrite of the card's fast maths against our routes, on Caveling at F16 and TF32. Same routes, same accuracy, speed within 3%: neither is better.

### Caveling speed
*Done 11 December*

Prompt reading about 24% faster (F16 maths and the grouped Q2_0 route) and answers about 50% faster (17 to 25 tokens per second), by recording the card's work once and replaying it, after fixing a memory leak in the replay code. Same answers word for word. [Read the dev log post](/devlog/caveling-answers-faster).

### Faster answers on the other models
*Done 11 December*

The replay that made Caveling answer 50% faster, tried on all 14 other models. Two gained: Qwen 3.6 and Qwen 4 (smaller file) answer about 8% faster, with the same answers and the same accuracy, and it is on for both. The rest gained nothing or got slower, so it stays off for them. [Read the dev log post](/devlog/faster-answers-on-every-model).

### Smaller files for the big models
*Done 12 December*

With draft-and-check ruled out on these models, the lever that was left was how much of each model fits on the card. A lower-precision file lets more of it stay on the card: Gemma 4 26B answers about 27% faster (34.3 to 43.6 words per second) and Qwen 3.6 about 8% (42.1 to 45.6), both checked for accuracy first, with Gemma also checked across twelve rendered pages. Qwen 4's smaller file gave only 3%, so it keeps its file. Other draft types and prefetch were then measured and closed. [Read the dev log post](/devlog/smaller-files-bigger-models).

## Next

### Qwen 3.8 27B
*Next, owner's choice 12 December*

The slowest of the big models: a dense 27B whose file nearly fills the card. The first job is to find out whether its file or the way it is split across memory is the limit, before changing anything. One earlier run ended in an "out of resources" crash that needs to be understood.

### Gemma 4 12B
*Planned*

Google's 12B model, tested with two files that share a shape but use different number formats. Its small helper model doubles answer speed (94 against 45 words per second), but accuracy work comes first: the card and the processor disagree more on Gemma than on other models, and we want to know why. Deferred behind the big models on 12 December 2026.

## After that

### LFM2.5 24B-A2B, Ternary Bonsai 2.5 27B, MiniCPM5 15B-A2.5B
*First look done 7 December*

Three more models had a first look and wait their turn. Two of them showed accuracy faults that will get the same treatment as Gemma 4 12B, and Bonsai's crash is on the list.

### Our own model benchmark
*Paused*

A set of showcase and quick-set prompts built to judge models by what they write, not only by speed. The showcase has been run on the main models; the rest waits.

### Full benchmark of every model
*Planned, at the end*

When the engine work is finished, every model gets one complete benchmark so the numbers are all comparable.

### Version 1.0
*Planned*

A production release covering every optimised model, with safe fallbacks and every experimental switch left off unless proven.

## Ideas on the shelf

These came from reading 56 research papers and from the Strata study. Each is its own step, measured and accepted before the next, and none is scheduled.

### Draft-and-check on big models
*Ruled out 12 December*

A small model guesses ahead and the big one checks the guesses. Tried three ways on the big models (their own draft heads, a DFlash helper file, and an n-gram drafter). All cost speed or were neutral, because checking several words at once multiplies the experts the card must load. It stays only where the whole model fits on the card, such as Mellum and Gemma 4 12B.

### Safety checks from Strata
*Idea*

Cheap guards for the Intel card: check that memory is not aliased, cap how long we wait on the card, and fill big buffers in chunks.

### Longer chats in less memory
*Idea*

Test shrinking the chat memory further (8-bit keys with 4-bit values) against the accuracy limits.

### Faster chat follow-ups
*Idea*

Check that saved conversation checkpoints are reused in real chats on the newer models.

### Less overthinking
*Idea*

A simple limit on how long a thinking model may think, and a stop when it repeats itself.

### Faster prompt reading on Qwen models
*Idea*

Qwen 3.8 and 4 read long prompts one word at a time in one layer type. A faster version is worth writing only if that layer takes over a fifth of the time.

### Lower-bit files for larger models
*Done 12 December*

Files at about 2 to 3 bits for models too big for the card were measured on Gemma 4 26B and Qwen 3.6: the smaller files leave more of each model on the card and answer 27% and 8% faster, checked for accuracy first. The all-on-card version passed the 11,300 MiB limit at a real chat length and was rejected. See [Smaller files for the big models](/devlog/smaller-files-bigger-models).

## Ruled out or parked

These were tried or studied and closed with evidence, so nobody has to repeat them.

- **Graph capture on Inkling:** Inkling's weight scales block it. (It now works on Caveling.)
- **Larger fast-maths tile:** up to 1.7% quicker alone, no change on the whole model.
- **Draft model for Inkling:** right 43% of the time, but answers 11% slower overall.
- **Draft-and-check on the big models:** the model's own draft heads, a DFlash helper and an n-gram drafter all cost speed or were neutral; checking several words multiplies the experts the card must load.
- **Skipping near-zero work:** weakest option for these models; parked.
- **Computing missed experts on the processor:** about 3 times slower than uploading them on this machine.

The rules throughout: one thing at a time, accuracy checked against a processor-only reference, the kernel log watched on every card run, and every new switch off by default until it earns its place.
