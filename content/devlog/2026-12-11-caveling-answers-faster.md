+++
title = "Caveling answers 50% faster"
summary = "One day on Caveling 2 Mini: a fair test of upstream's new maths code, two quick wins on prompt reading, and a replay trick that makes answers half again as fast once its memory leak was found."
tags = ["llama", "b580", "caveling"]
project = "llama"
+++
Caveling 2 Mini is the model I use most on the Intel Arc B580. On 11 December I spent the day on its speed. It now reads prompts about 24% faster and writes answers about 50% faster than in the morning, with the same answers.

## First, a fair test of upstream's new maths code

llama.cpp upstream rewrote the code behind the card's fast matrix maths, in the same file as our own routes. On 9 December the first comparison could not tell the two builds apart, because at our default precision neither of them uses the fast route at all.

So this time both builds ran Caveling at the two precisions where the fast route switches on, F16 and TF32. Both builds sent the same work down the same routes, passed every card test, and matched on accuracy. Speed differed by 3% or less, which is inside the normal run-to-run spread. The rewrite is neither better nor worse for us, so we can take it later without worry.

## Two quick wins on prompt reading

That test showed something else: at F16, Caveling read prompts faster than at our usual F32 setting. Measured side by side in one sitting, it reads 171 tokens a second against 148, which is 15% faster, with the same accuracy.

It also showed that about a quarter of Caveling's expert work used a 2-bit format (Q2_0) that still ran one expert at a time. We have a grouped route for that format, which we had left off because it did not help Inkling. On Caveling it helps: prompts go from 169 to 183 tokens a second, a further 8%, with the same accuracy.

Both are now on for Caveling. Answer speed did not move, though. It stayed at about 19 tokens a second.

## Why answers were slow

Caveling reads about 1.5 to 3 GB of weights for each word it writes. At 19 words a second that is about 50 GB a second, a tenth of what the card's memory can deliver. So the card was not waiting on memory. It was waiting on overhead: every word means thousands of small jobs, and sending each one to the card costs time.

The card can record the whole list of jobs once and then replay it for each word. In December this was blocked on Inkling, because some of Inkling's weights carry extra scale numbers the recording code cannot handle. Caveling has none of those. Switched on, answers went from about 17 to 25 tokens a second, and the answers matched word for word.

## Two problems on the way

**Prompts got slower.** Prompt reading dropped 40%, because every chunk of a prompt was recorded afresh, and recording cost more than replay saved. The fix records only the one-word-at-a-time work of writing answers. Prompt speed came back.

**Card memory crept up.** With recording on, the card's memory grew by about 1.6 MB with every request and never levelled off. A busy day of about a thousand requests would have used more than a gigabyte extra.

Counting what the recording code did per request found the cause. As a conversation grows, the shape of the work changes, and the code tries to update the existing recording. The update kept failing, because the recording contained plain memory copies, which can't be updated. So it built a whole new recording each time, and memory from the old ones was not fully given back. The fix does those copies with a tiny card program while recording, so updates succeed. One more setting keeps recordings instead of throwing them away after ten idle seconds, because rebuilding after every pause brought a little of the creep back.

After both fixes, 40 requests with a pause after each left card memory flat, from 10,410 to 10,411 MB, the same as with recording off.

## The checks

- Every card operation test passes with recording on and off.
- Accuracy against the processor-only reference is identical to the last digit.
- Greedy answers match word for word with recording on and off.
- A run of 40 requests with prompts up to about 20,000 words held its speed from first to last.
- No card errors appeared in the kernel log all day.

## Small surprises along the way

- The first real-server test showed recording making answers slower. It was off in both runs: our launch script loads the standard settings, which switch it off, over the top of the test's own setting.
- One memory test was started while another test's server was still running, so its requests went to the wrong server. The results were thrown away and the test was run again on its own.

## What is next

The same answer-speed work on the other models, one at a time, because some models carry things the recording code cannot handle. After that, accuracy work on Gemma 4 12B.
