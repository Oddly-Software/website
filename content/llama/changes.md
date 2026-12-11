+++
title = "What we changed"
kind = "Engine"
tagline = "Every change we made to the card code, what it did, and the ideas we tried and put aside."
status = "Updated 11 December 2026"
order = 4
+++
Oddly llama is a copy of llama.cpp with our own changes for the Intel Arc B580. Each change has its own switch and is off in the code until we choose to turn it on. The switches below are the ones we run every day. All figures were measured on the B580 and are written down in our project records.

## In everyday use

| Change | What it does | What we measured | Used for |
|---|---|---|---|
| Attention on the card | Runs the attention part of Inkling's layers on the card instead of quietly on the processor. | Prompt reading 35.9% faster, answer writing 25.1% faster (eight alternating sessions). A 64K context fits. Accuracy as close to the processor-only answer as before. | Inkling 2 Mini |
| Direct reads of 8-bit chat memory | The fast attention kernel reads an 8-bit conversation memory straight from memory, instead of copying it through a slow shared area first. | Qwen3-VL 8B at 32K history: 29.2 against 40.7 tokens per second to write. MiniCPM5 15B at 64K: 54.6 against 67.2. Short chats unchanged. One-word accuracy unchanged. No effect on Inkling. | Long chats on models with 128-wide attention |
| Reordered 2-bit weights | Puts Q2_0 weights in the card's preferred layout the first time they are used for writing. | Ternary Bonsai 2.5 27B writes 34.9 tokens per second against 9.8. Bonsai 2 9B 75.6 against 29.7. Prompt speed unchanged. About 100 MiB more card memory at peak. | Ternary Bonsai |
| Repeatable answers | Asks the matrix library for kernels that add numbers in a fixed order, so the same request gives the same answer on every run and after a restart. | Checked word for word on Gemma 4 12B and Mellum. Gemma 4 12B reads prompts at 427.3 against 427.7 tokens per second, so no speed cost. | Every model |
| Sliced weight conversion | Converts a big weight for the library in pieces of at most 256 MB. | Scoring every word of a 512-word batch no longer runs the card out of memory on models with big vocabularies. Same scores as before. Qwen3-VL uses 2.2 GB less card memory. | Accuracy checks |
| Replay for answer words | Records the card's work for one answer word once and replays it for the next words, and updates the recording in place as the chat grows. | Caveling 2 Mini answers 25.3 against 16.7 tokens per second in the real server. Prompt reading unchanged. Accuracy identical, answers word for word the same, card memory flat over 40 requests. Qwen 3.6 42.7 against 39.4 and Qwen 4 (smaller file) 39.2 against 36.3 tokens per second, accuracy identical, card memory rising about 0.5 MB per request. Tried on 12 other models: no gain or slower, so off there. | Caveling 2 Mini, Qwen 3.6, Qwen 4 |
| F16 maths and grouped Q2_0 route | Runs the matrix maths at F16, and Caveling's 2-bit Q2_0 experts in one grouped pass. | Prompt reading 148 to 171 tokens per second (F16), then 169 to 183 (Q2_0 route), eight alternating sessions each. Accuracy unchanged. | Caveling 2 Mini |
| Q5_1 expert route | A grouped route for Q5_1 expert weights, so Mellum's helper-model checks run faster. | About 3% faster prompt reading at 512 words and 3% slower at 4096. Much steadier from run to run. Answer writing unchanged. | Mellum 2.1 |

## Tried and kept off

We keep these in the code, off by default, so the work is on record and can be picked up again.

| Idea | What it was meant to do | What we measured | Why it stays off |
|---|---|---|---|
| Grouped expert maths for 4-bit NVFP4 weights | Handle many experts in one pass. | Worked correctly, but writing answers got slower. | No whole-model gain. |
| Grouped expert maths for 2-bit Q2_0 weights on Inkling | Same idea for Q2_0. | Prompt reading up 0.3% to 3.3%, writing between 0.1% and 0.9% slower. The biggest accuracy error was higher (0.29 against 0.14). | The small gain does not cover the accuracy tail. On for Caveling, where it gives 8%. |
| Grouped expert maths for MXFP4 weights | Same idea for MXFP4. | Slower when tested alone: 91% to 209% longer. | A clear loss. |
| Larger fast-maths tile | A bigger tile for the card's matrix unit. | Up to 1.7% quicker on its own. | No change across the whole model. |
| Graph capture on Inkling | Record the work once and replay it. | The card code cannot capture Inkling, because of its weight scales. | Cannot be used on Inkling. On for Caveling (see above). |
| Draft model for Inkling | A small model guesses ahead and Inkling checks. | Right 43% of the time, but answers 11% slower overall. | A net loss. |
| Other number precisions | Do the matrix maths in TF32, BF16 or F16 instead of F32. | All three pass the accuracy limits. | The steadier F32 stays the default. Mellum and Caveling run at F16. |
| 8-bit chat memory for Inkling | Save about 1 GB at 64K. | Writing about 11% slower. | Inkling keeps full-size memory. |

## How a change gets in

A change goes in only after the card gives the same answers as the processor within fixed accuracy limits. Then speed is measured in alternating on and off sessions, and every session is reported. The owner decides whether a switch joins the everyday set.
