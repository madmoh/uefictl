# Knowledge format

Each file in `knowledge/` is compiled into uefictl. A file with a `board` line is the knowledge for one board identity. Put it in `knowledge/<vendor>/<board>-<bios version>.txt`, with lowercase letters and hyphens.

Each line has fields that tabs separate. Lines that start with `#` are comments.

## File lines

| Line | Fields | Meaning |
|---|---|---|
| `board` | vendor, board, BIOS version | The board identity. The values must be the same as `board_vendor`, `board_name` and `bios_version` in `/sys/class/dmi/id`. |
| `variable` | key, name, GUID, size | A UEFI variable in efivarfs. The key is the name, or `name@<first 8 GUID digits>` if two variables have the same name. uefictl does not interpret settings in a variable that has a different size. |
| `nvram` | key, name, GUID, size | A UEFI variable in the NVRAM area of the flash chip. Use it only when efivarfs does not show the variable. uefictl reads the AMI NVAR store in use from the read-only MTD device `BIOS` and needs root for it. If the store has no record for the variable, uefictl uses the default from the same store, as the firmware does. |
| `fixed` | key, hex bytes | A condition input that stays the same for all configurations that match this knowledge. In a comment, identify the source in the firmware code or hardware. Explain why the input stays the same. Never use it for the stored value of a setting. |
| `absent` | key | A variable that is not available. Conditions that use it are unknown. |
| `setupvar` | name | Only in `knowledge/uefi/`. A variable name that the uninterpreted readout shows. |

## Setting lines

A `setting` line starts a setting. The lines after it until the next `setting` line belong to it.

Trace each setting to its UEFI variable and check that its offset and width fit the verified layout. Compare the menu paths, encodings and conditions before you combine entries. Equal names can refer to different fields. One field can have several paths or different meanings under different conditions. Keep distinct meanings separate.

Use the exact labels and units from the setup menu. If other stored values determine the effective value that the setup menu shows, add an `effective` line. Use `type calculated` for an always greyed out setting only if the setup menu calculates the value and the stored value has no meaning.

| Line | Fields | Meaning |
|---|---|---|
| `setting` | variable key, offset, width | The position of the stored value. Offset and width are in bytes. The value is little-endian. |
| `path` | menu path | The menu path, with ` > ` between the parts, as the setup menu shows it. The first path is the one that uefictl shows. |
| `type` | `option` | The displayed value comes from the `option` lines. |
| `type` | `hex` | The displayed value is the hexadecimal stored value. |
| `type` | `text` | The displayed value is UCS-2 text that ends at the first zero character. The width can be more than 8 bytes. |
| `type` | `number`, factor, base, decimals, prefix, unit | Displayed value = base + factor × stored value. Decimals `-1` removes trailing zeros. |
| `type` | `calculated` | The setup menu shows a calculated value. The stored value has no meaning. |
| `option` | code, label | The label for one stored value, as the setup menu shows it. |
| `special` | code, label | A label for one stored value that replaces the `type` rule, for example `65535 Auto`. |
| `effective` | condition, label | If the condition is true, the firmware applies this effective value. The first true condition gives the value. Add it only when evidence shows the value for that condition. |
| `hide` | condition | If the condition is true, the setup menu hides the setting. |
| `grey` | condition | If the condition is true, the setup menu greys out the setting. |
| `route` | condition | One menu route to the setting. If the condition is true, the route is closed. If all routes are closed, the menu is restricted. Write `false` for an open route. |

## Conditions

Check each reference against its variable layout. Preserve each route so that one closed route cannot hide an open one.

Read inputs that can change with the hardware, access level or settings on each run. If you cannot read an input, use `absent` for an unavailable UEFI variable or `?` for an unknown input. One observation cannot establish a constant.

For `SystemAccess`, you can specify the administrator view with `fixed` and `00`. This value does not establish the access level of the person who runs uefictl. State which view you checked and which restrictions can differ in the user view.

A condition is in postfix form, with spaces between the tokens:

- `@<key>:<offset>:<width>` is a stored value.
- A decimal number is a constant. `true` and `false` are constants.
- `?` is an unknown value.
- `eq`, `ne`, `gt`, `ge`, `lt` and `le` compare the two values before them.
- `and`, `or` and `not` combine results. Unknown values follow three-valued logic.

Example: `@AmdSetup:58:1 1 eq not` is true when the byte at offset 58 of `AmdSetup` is not 1.

## Coverage

`knowledge/coverage.md` defines the tiers and lists each motherboard and BIOS version that has knowledge or evidence. Keep its structure:

- One `##` heading for each vendor and one `###` heading for each motherboard, with its SMBIOS board name and platform.
- A BIOS table with one row for each BIOS version, newest first. The tier agrees with the requirements in the tier table. The knowledge column links to the knowledge file.
- A live check table with one row for each computer on which a contributor compared the interpreted readout with the setup menu. Record only the facts that change settings or their visibility: date, motherboard revision, CPU and memory. Never record serial numbers or addresses.
