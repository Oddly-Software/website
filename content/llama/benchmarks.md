+++
title = "Benchmarks"
kind = "Results"
tagline = "Every model we have run on the Intel Arc B580: how fast it reads and answers, and whether it stays accurate."
status = "Updated 9 December 2026"
order = 3
+++
![Oddly llama: A.I Model Benchmarks, over a 1970s science fiction control room](/static/site/benchmarks/benchmarks.webp)

Every model in our collection that has been run on the card, measured the same way on the same desktop. 6 of the 13 measured models pass our accuracy check; the other 7 give answers that drift too far from a careful run on the processor, which is the main problem we are working on.

Speeds are tokens per second (a token is a word or part of a word): **prompt reading** is how fast the card takes in a 512-token prompt, **answer writing** how fast it writes a 128-token answer. **Accuracy** compares the card with a slow, exact run of the same file on the processor: to pass, the card must pick the same next word at least 98% of the time and stay close in how sure it is of each word.

A model marked **Archived** has had its file removed from our collection; its results stay here. **Active** models are still on disk.

## Best in each category

Chosen only from models that pass the accuracy check.

| Category | Model | Why |
|---|---|---|
| Everyday use | **Caveling 2 Mini** | The studio's daily model since 9 December. As fast as Inkling 2 Mini, but it thinks 31% less before answering and finished 6 of the 9 showcase tasks against Inkling's 5. |
| Coding | **Mellum 2.1 12B** | Made for programming. Reads prompts at about 2,100 tokens per second and answers at about 90 with its draft helper, all within the accuracy limits. |
| Fastest answers | **Mellum 2.1 12B** | 89 tokens per second, the fastest of the models that pass the accuracy check. |
| Long conversations | **Ling 3.0 tiny** | Its full 128K-token window fits on the card with room to spare (8.3 GB peak). Fast and accurate, though its answers were weak on our harder tasks. |
| Closest to the reference | **Ternary Bonsai 2.5 27B** | Picks the same next word as the processor run 99.83% of the time, the closest of any model so far. |

## Charts

![Bar chart of answer speed in tokens per second for 13 models; the fastest that pass the accuracy check is Mellum 2.1 12B at 89.](/static/site/benchmarks/answer-speed.svg)

![Bar chart of prompt reading speed in tokens per second for 13 models; Gemma 4 E4B and Mellum 2.1 12B read fastest, at about 2,200 and 2,100.](/static/site/benchmarks/prompt-speed.svg)

![Scatter chart of each model's answer speed against how often it picks the same next word as the processor run, with the 98% limit marked.](/static/site/benchmarks/accuracy-speed.svg)

![Bar chart: Inkling 2 Mini answer writing rose from 12.85 to 16.14 tokens per second, and Mellum 2.1 prompt reading from 1,370 to 2,438.](/static/site/benchmarks/before-after.svg)

Inkling 2 Mini wrote answers 26% faster once its attention moved from the processor to the card. Mellum 2.1 read prompts 78% faster with a new way of running its expert layers together; its plain answer speed did not change (86 before, 82.5 after on that file), and its faster answers come from a small draft helper that guesses ahead (about 90 tokens per second on our showcase tasks).

## All results

| Model | File | Prompt reading | Answer writing | Same next word | Accuracy | Status | Kept |
|---|---|---|---|---|---|---|---|
| Mellum 2.1 12B | Q5_K_S, 8.96 GB | 2,104 | 89 | 99.04% | Pass | Optimised | Active |
| Ling 3.0 tiny | Q6_K, 6.84 GB | about 1,360 | about 67 | 98.40% | Pass | Not yet optimised | Active |
| Ternary Bonsai 2.5 27B | Q2_0, 7.67 GB | 229.7 | 34.9 | 99.83% | Pass | Not yet optimised | Active |
| Inkling 2 Mini | UD-Q2_K_XL, 9.14 GB | 139.8 | 17.83 | 98.51% | Pass | Optimised | Active |
| Caveling 2 Mini | IQ2_S, 9.28 GB | 137 | 17.2 | 98.47% | Pass | Everyday model | Active |
| Qwen 3.8 27B | UD-Q2_K_XL, 9.95 GB | 203.5 | 15.2 | 98.21% | Pass | Not yet optimised | Active |
| LFM2.5 24B-A2B | UD-Q2_K_XL, 8.04 GB | 963.6 | 80.1 | 95.69% | Fail | Not yet optimised | Active |
| MiniCPM5 15B-A2.5B | Q4_K_M, 9.12 GB | 870.5 | 74.9 | 96.37% | Fail | Not yet optimised | Active |
| Qwen3-VL 8B | UD-Q4_K_XL, 5.15 GB | 816.9 | 67.6 | 97.14% | Fail | Not a target | Active |
| Gemma 4 E4B | UD-Q4_K_XL, 5.13 GB | 2,198 | 65.8 | 98.17% (fails one word at a time: 97.65%) | Fail | Not a target | Active |
| Ornith 1.5 9B | Q6_K, 7.56 GB | 789.8 | 53.7 | 96.86% | Fail | Not a target | Active |
| Gemma 4 12B (QAT) | Q4_0 (QAT), 6.72 GB | 450.6 | 47.5 | 93.29% | Fail | Not yet optimised | Active |
| Gemma 4 12B (UD) | UD-Q5_K_XL, 8.61 GB | 511.1 | 39.7 | 92.16% (one word at a time) | Fail | Not yet optimised | Active |

## In the collection, not measured yet

| Model | File | Why not yet | Kept |
|---|---|---|---|
| Gemma 4 26B-A4B | UD-Q3_K_XL, 12.91 GB | Larger than the card's memory; the first run stopped with a card reset. On hold. | Active |
| Qwen 3.6 35B-A3B | UD-IQ3_S, 13.68 GB | Larger than the card's memory. On hold. | Active |
| Qwen 4 35B-A3B | UD-IQ2_M and UD-IQ1_M | Waiting for the comparison with the Strata engine. On hold. | Active |
| MiniCPM-V 4.7 35B-A3B | IQ3_M, 15.44 GB | Larger than the card's memory. Not tested yet. | Active |
| Small models (Ternary Bonsai 2 9B, Qwen3.5 4B, LFM3 1.7B, MiniCPM5 2B, LFM2.5 8B-A1B) | various | Tried in a short side study for a smaller second card on 7 December 2026; their answers were too weak to pursue, and the figures are not on this page. | Active |

## How these were measured

One desktop: an Intel Arc B580 12 GB that also drives the screen, a Ryzen 5 2600 and 16 GB of memory, on Debian 13. Speeds come from llama.cpp's own benchmark tool at the release precision, averaged over several sessions; the accuracy check runs a standard text through the card and through the processor and compares every word. Figures are as recorded up to 9 December 2026. Models still marked not yet optimised will change as the work reaches them.
