+++
title = "Running models bigger than the card"
summary = "Five models that do not fit in the B580's 12 GB now run on it: a crash fixed, an expert cache measured, and everyday settings chosen."
tags = ["llama", "b580", "moe"]
project = "llama"
+++
The Intel Arc B580 has 12 GB of memory. Some of the models I want to run are bigger than that: Gemma 4 26B, Qwen 4 35B, Qwen 3.6 35B and MiniCPM-V 4.7 35B. On 10 December I set out to make them run, and today they do.

## How a model bigger than the card can run at all

These are mixture-of-experts models. Each layer holds many small "experts", and each word uses only a few of them. So the card can hold the parts every word needs, while some layers' experts stay in the computer's main memory. llama.cpp already supports this split, and it has an expert cache that keeps the most-used experts on the card.

## First it crashed

Every time one of these models read its first real prompt, the card's copy engine reset and the server died. The kernel log said `Engine memory CAT error` on the copy engine, the same signature as a Gemma crash two days earlier.

The cause was one missing step. When a model is loaded, llama.cpp maps the model file into memory instead of reading it in. To read a prompt faster, it copies the experts it needs onto the card for that batch, straight from that mapped file. The B580's copy engine cannot read ordinary memory like that; it needs "pinned" memory set aside for the card. Our engine's normal loading code already copied through pinned memory for exactly this reason, but this faster path did not.

The fix is 32 lines in one file: when the source is memory the card does not know about, copy it through the pinned slots first. Models that fit on the card are not affected. With the fix, prompt reading went from 48 tokens a second (with the fast path switched off, the old workaround) to 180.

## What the expert cache is worth

For each model I moved layers between the card and main memory until the card was nearly full, then gave the leftover memory to the expert cache. I keep every run below 11,300 MB of card memory and watch the kernel log, stopping at the first error line. None appeared all day.

The cache is the big win. Qwen 4 35B (the smaller IQ1_M file) writes 10.3 tokens a second without it and 35.7 with it, three and a half times faster. Gemma 4 26B goes from 25.8 to 32.6.

Speed tests often repeat one piece of text, which could flatter a cache. So I also ran all 12 of our showcase prompts (fireworks, a lighthouse cutaway, Snake, a Rubik's cube, the Amiga ball and more) on both models, with and without the cache. The gain held on every prompt.

## Does the cache change the answers?

On the standard scoring test, the answers came out the same with and without the cache. But in real chat, answers sometimes changed wording after 40 to 130 words. Before blaming the cache, I moved some layers between card and processor with no cache at all, and that changed an answer too. The card and the processor round numbers slightly differently, so where an expert's maths runs can nudge a close choice of word. The answers read just as well either way.

## Long chats

Chat memory grows with the conversation, and it competes with the cache for card space. Every model fits at 16K, 32K and 64K tokens. I chose 32K for all five, because they stay close to full speed there. Writing speed at 32K, in tokens a second:

| Model | Speed |
|---|---|
| Qwen 3.6 35B-A3B | 38.5 |
| Qwen 4 35B-A3B, IQ1_M | 34.2 |
| MiniCPM-V 4.7 35B-A3B | 33.6 |
| Gemma 4 26B-A4B | 32.1 |
| Qwen 4 35B-A3B, IQ2_M | 30.5 |

Gemma surprised me. Keeping more of its layers in main memory, which sounds slower, made it faster, because it freed room for a bigger cache.

Models that can read pictures load an image reader of about 1.1 GB on the card, so they get a smaller cache and write a little slower: about 27 tokens a second for Gemma and MiniCPM-V, and 31 for Qwen 3.6.

## Will it hold up?

Qwen 3.6 answered 110 requests in a row over 33 minutes. The first ten and the last ten averaged the same 41 tokens a second, with no errors.

## Small surprises along the way

- One test batch never started. It was waiting for the previous batch to finish by looking for its name among running programs, and it kept finding its own name.
- Opening Steam or using Brave during a run takes card memory and time. It never broke a run, but it did slow a few answers, which is why some figures were measured twice.

## What is next

The fix is in our main build, and the five models are in our launch scripts with these settings. Next come three models that load but give wrong answers or crash (LFM2.5 24B, MiniCPM5 15B and Ternary Bonsai 2.5 27B), then the paused comparison with upstream's new matrix code.
