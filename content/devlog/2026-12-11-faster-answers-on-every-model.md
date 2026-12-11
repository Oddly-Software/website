+++
title = "Faster answers on every model? Two out of fourteen"
summary = "The replay trick that made Caveling answer 50% faster, tried on all the other models in one automatic run. Two Qwen models gained 8%; for the rest it did nothing or got in the way."
tags = ["llama", "b580", "qwen"]
project = "llama"
+++
Earlier today, replaying the card's recorded work made Caveling 2 Mini answer about 50% faster. The obvious next question was whether every other model would get the same boost. So in the afternoon of 11 December I tried it on all 14 of them, in one run that tested everything by itself.

## How the test worked

Each model was started twice with replay off and twice with replay on, taking turns, and each time it wrote three fixed answers of 256 words. That gave its answer speed both ways, and a check that the answers came out word for word the same.

Models that gained more than 5% then went through two more checks without anyone watching. The first was accuracy: how far the card's answers drift from a processor-only reference, with replay off and on. The second was card memory over a long session of 60 mixed chats. Card memory was where Caveling first went wrong.

## The results

Every model wrote the same answers with replay on as with it off. Speed is another story.

| Model | Replay off | Replay on | Change |
|---|---|---|---|
| Qwen 3.6 35B-A3B | 39.4 | 42.7 | +8% |
| Qwen 4 35B-A3B (smaller file) | 36.3 | 39.2 | +8% |
| Gemma 4 26B-A4B | 35.9 | 37.2 | +4% |
| Mellum, Gemma E4B, Ornith, Qwen3-VL, Qwen 3.8, LFM, Bonsai, MiniCPM5 | | | -2% to +2% |
| Gemma 4 12B | 46.1 | 44.2 | -4% |
| Qwen 4 35B-A3B (larger file) | 28.0 | 25.0 | -11% |
| MiniCPM-V 4.7 | 28.8 | 18.8 | -35% |

Speeds are answer words per second, on the Intel Arc B580.

## Why Caveling was special

Replay saves time on the small jobs the card is sent for every word. Caveling has an unusually large number of them, because some of its layers run three times per word, so that overhead was most of its time. Most other models spend their time elsewhere: reading weights from memory or, for the big models, waiting on the processor, which holds part of the model. Replay can't help with either of those. On MiniCPM-V and the larger Qwen 4 file it gets in the way.

## The two that gained

Qwen 3.6 and the smaller Qwen 4 file both passed the accuracy check: identical to the last digit with replay off and on. Card memory rose slightly over the long session, by about half a megabyte per chat, without levelling off. Over a long day that adds up to a few hundred megabytes, and restarting the model clears it. I switched replay on for both, so they answer about 8% faster from today.

## Small surprises along the way

- The first accuracy and memory checks failed. The accuracy tool started without the maths library settings it needs, and the memory test asked for longer prompts than our sample text held. Both were fixed, and the checks ran again.
- A command meant to stop the test server also stopped the check that had just started it, because the check's own command line contained the same name. A narrower stop command fixed it.

## What is next

Finding out where the small memory creep comes from, by running the same long session with replay off. Then accuracy work on Gemma 4 12B.
