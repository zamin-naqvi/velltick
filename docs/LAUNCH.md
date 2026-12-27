# Launch drafts · hold for approval

Check the release checklist, code signing, download URLs and privacy review before publishing anything.

## Hacker News

**Show HN — Velltick, a Rust performance recorder for Windows**

A laptop stalls, then recovers before I can sort the process list. I built Velltick to let me rewind. A global shortcut keeps up to a minute before the trigger and another fifteen seconds afterward. The local replay viewer can inspect an export without sending my process list anywhere. I would especially like feedback on sampling overhead and how to represent gaps on a busy system.

## Reddit

**I built a Windows task monitor that remembers exited processes**

The History view lets you click the highest sampled CPU reading and inspect what was running then. The inspector distinguishes file metadata from a name-based explanation. I’m looking for reports from people with hybrid graphics, high-DPI displays and unusual workloads. Please use a disposable workload and review anything you share.

## X

The freeze is gone. What was running? Velltick keeps a rolling Windows performance timeline. Capture an incident, rewind to the busiest sample and inspect an exited process. Built in Rust. Local replay files, no account.

## Product Hunt

**Velltick — Rewind the slowdown.**

Inspect the moments before a Windows slowdown, compare two snapshots and share a numeric replay. Developers can run a build under the bundled CLI and compare elapsed time, CPU time and peak commit in Markdown.

## GitHub Discussions

Which measurement would make your next performance investigation easier? Include your Windows build and a minimal workload. Tell us how you’d distinguish a real regression from startup, cache or power-mode differences. Please avoid raw process lists.

## Four-week calendar

| Week | Demonstration | Feedback prompt |
|---|---|---|
| 1 | 15-second overview, CPU detail, inspector, rewind and mini monitor | Can you find the event without a tutorial? |
| 2 | A short-lived child process disappears before sorting | Which event details are missing? |
| 3 | Run the same Rust build twice and compare reports | How should cache state be described? |
| 4 | Disconnect the network and open a redacted file locally | Which fields would you withhold? |
