# UEFI Control (uefictl)

Read the firmware settings of your computer motherboard.

## Installation

Download the [latest release](https://github.com/madmoh/uefictl/releases/latest) or install a package from the [Arch User Repository (AUR)](https://aur.archlinux.org/packages?K=uefictl).

To install with Cargo, run this command.

```bash
cargo install --git https://github.com/madmoh/uefictl
```

## Usage

```bash
uefictl          # Show the settings.
uefictl cpu      # Show settings that match "cpu".
uefictl --all    # Include hidden settings and settings in restricted menus.
```

## Output

- For a supported motherboard and BIOS version, settings appear under their setup menu paths.
- Stored values appear as text or numbers from the setup menu.
- Greyed-out settings carry the label `(greyed out)`.
- The boot order appears under `Boot` when available.
- For motherboards and BIOS versions with only basic support, the readout shows stored values as bytes.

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
