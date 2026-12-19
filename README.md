# UEFI Control (uefictl)

Read the firmware settings of your computer motherboard.

## Installation

Download the [latest release](https://github.com/madmoh/uefictl/releases/latest) or install a package from the [Arch User Repository (AUR)](https://aur.archlinux.org/packages?K=uefictl).

To install with Cargo, run this command.

```bash
cargo install --git https://github.com/madmoh/uefictl
```

## Usage

Run `uefictl` to read all settings as YAML. To select visible settings, pipe the output to [yq](https://github.com/mikefarah/yq).

```bash
uefictl | yq '.settings[] | select(.status == "visible")'
```

## Output

- The readout starts with the board identity and boot order. A missing boot description appears as `null`.
- For a supported motherboard and BIOS version, visible settings appear first. Each row includes the setting, displayed value, status, menu path and ID. The ID identifies the variable key, byte offset, width in bytes and occurrence in the knowledge file. `other_paths` lists additional menu paths.
- Hidden settings remain in the readout. `menu restricted` means that all routes to the menu are closed.
- `effective_value` shows the value that the firmware applies, when the knowledge gives it.
- A `null` displayed value has a `note` with the reason. `stored_value` gives the stored value as a hexadecimal number, and `possible_values` lists any matching labels.
- With basic support, each UEFI variable has a name, GUID, size and stored bytes with hexadecimal offsets.

## Contributing

Run `uefictl contribute` to start the first available coding agent. Run `uefictl contribute --help` to list the agents on your computer. To select one, use its command name, for example `uefictl contribute opencode`.

The agent follows the [contribution guide](guides/contribute.md) to set up a workspace, collect evidence and prepare a pull request for your motherboard. It asks for approval before it submits the pull request.

## Limitations

- Linux must start in UEFI mode. Legacy BIOS settings are currently unsupported.
- See [coverage](knowledge/coverage.md) for motherboard models, BIOS versions and test tiers.
- When the firmware selects a value automatically, the effective value can differ from the displayed value.
- Access is read-only. Future support for writing will require a tested configuration.

## Credits

Thanks to the contributors to [uefisettings](https://github.com/linuxboot/uefisettings), [uefi-mirror](https://github.com/chadcox/uefi-mirror) and [UEFITool](https://github.com/LongSoft/UEFITool). See the [full credits](CREDITS.md).
