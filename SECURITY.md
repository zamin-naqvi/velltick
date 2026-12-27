# Security and privacy

Report vulnerabilities privately to the repository owner using GitHub private vulnerability reporting if enabled. Otherwise request a private contact channel without posting reproduction details. Include the commit, OS build, expected and observed behavior and a minimal disposable fixture.

Run Velltick as a standard user. It installs no privileged service or driver. It never replaces Task Manager, changes security policy or automatically ends observed processes. Destructive actions require confirmation. The native boundary refuses system paths, critical processes, unverified identities and non-windowed targets. Use care with user-launched apps and shortcuts. These protections cannot classify every third-party application.

The rolling recorder is local. Optional incident files and snapshots include executable names, measurements and identifiers. Selected-process exports, screenshots, startup names and settings can identify a user. Keep them private. Default replay exports use per-recording IDs, relative times and resource samples. They omit filenames, raw PIDs, paths, arguments, addresses and usernames. Resource patterns and foreground timing can still reveal activity. Inspect every export before sharing. The viewer has a restrictive content security policy, no CDN and no upload action.

Velltick does not encrypt local files. Protect your Windows profile and remove exports separately. Uninstalling leaves user data intact, including disabled startup shortcuts. Restore wanted shortcuts before deleting the data folder. The CLI launches only the command explicitly supplied by the caller. Use trusted commands and review CI inputs.
