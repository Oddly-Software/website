+++
title = "Smaller files fit more of the big models on the card: Gemma 26B 27% faster"
summary = "Gemma 4 26B and Qwen 3.6 now answer faster because a smaller file leaves more of each model on the card. Gemma gained 27%, Qwen 3.6 8%. Qwen 4's smaller file gave 3%, so it stays. Other draft types and prefetch were measured and closed."
tags = ["llama", "b580", "gemma", "qwen"]
project = "llama"
+++
Earlier today the draft-and-check idea was ruled out on the big models: a small helper model guessing the next words cost more time than it saved. That left one lever that still changes what the card can do for these models, and it is the simplest one: how much of each model fits in the card's own memory.

## Why a smaller file helps

The card has 12 GB. Gemma 4 26B and Qwen 3.6 are both bigger than that, so some of their layers sit in the computer's slower memory, and every answer waits on the parts that do. A smaller file is the same model at lower precision: a little less exact, but it leaves more of itself on the card, where it is quick to read.

I downloaded a set of smaller files and checked every one against its published checksum before using it. Then each was measured against the file we already ran, in the same session, with the same prompt and the same settings, so the comparisons are fair to each other. A real chat length means a prompt of about 16,000 to 19,000 words' worth of tokens in a 32,000-token window, which is how these models actually get used.

## The results

Speed is answer words per second on the B580.

| Model | Current file | Smaller file | Change |
|---|---|---|---|
| Gemma 4 26B-A4B | 34.3 | 43.6 | +27% |
| Qwen 3.6 35B-A3B | 42.1 | 45.6 | +8% |
| Qwen 4 35B-A3B | 37.2 | 38.3 | +3%, file kept |

Gemma gained the most, and it is the model where the smaller file changes the most about where its layers live. The smallest file of all, with every expert on the card, would have been faster still, but at a real chat length it reached 11,460 MiB of card memory against our 11,300 MiB limit, before the desktop takes anything. So Gemma keeps 12 layers' experts in main memory, and that is the setting we run.

Qwen 3.6 gained a solid 8%, and its smaller file also carries four more layers' experts on the card. Qwen 4's smaller file gave only 3%, so I kept the file it already had: a weaker file for 3% is not a good trade.

On the twelve showcase pages, where the models draw a full page each, Gemma wrote at 45 to 48 words per second on the new file against 31 to 35 on the old one.

## Was the quality still there

Lower precision means the model's numbers are slightly less exact. The honest question is how often that changes what it would have said. I compared each new file against the old one over about 1,024 tokens at the same settings, measuring how far the next-word probabilities drift (a number called KL divergence; smaller is closer).

- Qwen 3.6: the typical drift is small, 0.020, the worst 5% of words drift by 0.42, and the single worst word by 2.8. The drift is spread evenly, with no odd spikes.
- Gemma 26B: most words are almost unchanged (typical drift 0.010), but a few are very different: the worst 5% reach 5.36 and the single worst word 25.6. That "most fine, a few extreme" pattern is the one that can produce an occasional confidently wrong word.

For scale, the worst disagreement between the card and the processor that we have accepted before is about 0.005 by this measure. These files are 20 to 180 times that, which is expected when the file itself changes. Because Gemma's tail is the risky kind, I did not switch it on the number alone. I ran all twelve showcase pages on both Gemma files, greedy and with thinking off, and screenshotted each page two seconds and eight seconds after it opened.

Every page drew on both files, with no console errors on either, and the quality was comparable. Differences were stylistic; the new file's pelican drawing was at least as good as the old one's. The one physics weakness, the spinning-balls page, is in both: the old file throws its balls off the edge by eight seconds, the new one piles them in a corner. One limit on that gate: the answers were capped at 3,000 tokens, so ten of the twelve pages are cut short on both files, and the comparison is between two equally truncated pages rather than finished ones.

## Other draft types, and prefetch

Two more ideas were on the list, and both are now closed with evidence rather than left as maybes.

Draft-and-check with a different kind of draft (DFlash) was worse than the first attempt: it cost about 53% of the speed, its acceptance rate fell as it guessed further ahead, and the helper file alone pushed the card past the limit. A no-model drafting method, n-gram, was exactly neutral: nothing repeated, so nothing was guessed, and the answer was identical. Draft-and-check has now failed on these models in three different ways, for the same underlying reason: checking several words at once multiplies the experts the card must load, and the cache cannot hold them.

The prefetch idea was to read experts from main memory before they are needed. Measuring the existing expert cache first showed it saturates at about 2,000 MiB, and changing the read-ahead depth from 4 to 8 to 16 slots made no difference. The uploads are not on the critical path at these splits, so new prefetch code would have been wasted work and I did not write it.

One useful by-product: because the cache saturates below where it was set, Qwen 3.6's cache drops from 3,250 to 2,000 MiB and gives back about 1.2 GB of card memory. Three alternating pairs put it at 46.33 against 46.89 words per second, a 1.2% gap with overlapping results, so the extra headroom is close to free.

I also re-checked the answer-word replay that was switched on for Qwen 3.6 in November: on the new file it is still worth about 5% (46.9 with, 44.7 without), so it keeps its place.

## What is next

Qwen 3.8 27B is the next target. It is the slowest of the big models, a dense 27B whose file nearly fills the card, and the first job is to find out whether its file or the way it is split across memory is the limit before changing anything.
