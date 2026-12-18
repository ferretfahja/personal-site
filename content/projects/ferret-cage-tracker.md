+++
title = "Ferret Cage Tracker"
description = "A shared cleaning board for Ferret Dreams Rescue & Adoption. Volunteers log bedding, water and food from their phones, and everyone's screen updates live."
weight = 1

[extra]
stack = ["Rust", "Axum", "SQLite", "Svelte"]
live = "https://cage-tracker.spaceferret.dev"
source = "https://codeberg.org/spaceferret/ferret-cage-tracker"
+++

[Ferret Dreams](https://ferretdreams.org) used to track cleaning on a paper clipboard. It worked, but only one person could read it at a time, and nothing told you which cages were overdue.

The tracker keeps the same layout and adds what paper can't do:

- **Color coding** shows which cages are fresh, due soon or overdue.
- **Live updates** reach every open phone as soon as someone logs a clean.
- **Volunteer and admin modes** let volunteers log cleans while admins manage the cages.

It runs as a single container: a Rust server with an SQLite database that also serves the Svelte frontend.
