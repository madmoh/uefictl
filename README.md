# uefictl

uefictl shows the settings of the motherboard firmware (UEFI or legacy BIOS) as the setup menu shows them.

## Install

    cargo install --git https://github.com/madmoh/uefictl

Or download `uefictl` from the [latest release](https://github.com/madmoh/uefictl/releases/latest).

## Use

    uefictl          Show the settings.
    uefictl cpu      Show only the settings that match "cpu".
    uefictl --all    Also show hidden settings.

## What to expect

For a motherboard with knowledge, uefictl shows each setting with its menu path and the value that the setup menu shows. It marks greyed-out settings. For other motherboards, it shows the stored values of the setup variables as bytes.

uefictl shows stored values. The hardware can use different effective values, for example when a setting is Auto.

## Contribute

Run `uefictl contribute`. It starts your coding agent, such as Claude Code or Codex, with the contribution guide. The agent collects evidence, adds knowledge for your motherboard and prepares a pull request.

## Limitations

- Each motherboard with UEFI has basic support. Few motherboards have the interpreted readout. [Coverage](knowledge/coverage.md) lists them with their BIOS versions and test tiers.
- All motherboards that run Linux with UEFI or legacy BIOS are in scope. uefictl does not read legacy BIOS settings yet.
- uefictl does not change settings. Writing can come after more contribution, only for tested configurations and after extensive testing.
