+++
title = "Replacing a ferret rescue's clipboard"
date = 2026-12-18
draft = true
+++

[Ferret Dreams](https://ferretdreams.org) has 30 cages on its cleaning schedule. Each one needs fresh bedding, a water bowl change and a food change every two weeks. That all used to live on a paper clipboard.

The clipboard worked. But only one person could read it at a time, and it never told anyone what was overdue.

So I built [a tracker](@/projects/ferret-cage-tracker.md). It looks like the old sheet on purpose, because nobody volunteers at a ferret rescue to learn new software. Green means fresh, yellow means due soon and red means overdue.

## What I got wrong

**Computers can't count cages.** Sorted as text, cage 10 W comes right after 1 T, and cage 2 B shows up much later. The fix was to sort by the number at the front first:

```sql
ORDER BY CAST(cage_no AS INTEGER), cage_no
```

**Logging was too slow.** Each task on each cage was its own trip through a pop-up. Fully cleaning two cages meant six trips. Now you tick the cages, tick the tasks and save once.

**You couldn't delete a cage.** Once a cage had any cleaning history, the database refused to remove it, and the app didn't say why.

None of that showed up until there were real cages and real data in it.

## What's next

More small tools for the rescue, as long as they save volunteers time. If you'd like to help the ferrets directly, you can [donate](https://www.ferretdreams.org/help-us-help-ferrets) or [adopt one](https://ferretdreams.org/our-adoption-process).
