# Coverage

Each motherboard with UEFI has basic support. Run uefictl to see what it shows on yours. The motherboards in this file have more.

## Tiers

| Tier | Requirement | What uefictl shows |
|---|---|---|
| Basic | None. This is the tier of each motherboard that this file does not list. | The boot order and the uninterpreted readout. |
| Live-tested | uefictl has knowledge for the board identity. A contributor compared the interpreted readout with the setup menu on one computer, and all compared values agree. | The interpreted readout. Other CPUs, memory or settings can show differences. |
| Extensively tested | Live-tested on two or more computers with different CPUs or memory. Contributors compared each setup menu page, two or more stored values for each vendor encoding, and the conditions that hide or grey out settings. | The interpreted readout, checked on more than one setup. |

No tier allows writing.

## Gigabyte Technology Co., Ltd.

### X570 AORUS MASTER

SMBIOS board name: `X570 AORUS MASTER`. Platform: AMD AM4, X570. SMBIOS reports the revision as `Default string`.

| BIOS version | BIOS date | Tier | Knowledge | Live checks | Evidence |
|---|---|---|---|---|---|
| F40e | 2026-11-17 | Basic | | | firmware image |
| F40d | 2026-09-17 | Live-tested | [x570-aorus-master-f40d.txt](gigabyte/x570-aorus-master-f40d.txt) | A | firmware image; efivarfs; setup menu video; preboot collector; live menu database |
| F40a | 2026-04-14 | Basic | | | firmware image |
| F39 | 2025-10-28 | Basic | | | firmware image |

| Live check | Date | Revision | CPU | Memory | Compared |
|---|---|---|---|---|---|
| A | 2026-12-19 | 1.0 | AMD Ryzen 9 3900X | 2 × 32 GB Corsair CMK32GX4M1D3000C16 at 3000 MT/s | The setup menu pages in the setup menu video |

### X570 AORUS ULTRA

SMBIOS board name: `X570 AORUS ULTRA`. Platform: AMD AM4, X570.

| BIOS version | BIOS date | Tier | Knowledge | Live checks | Evidence |
|---|---|---|---|---|---|
| F39 | 2025-10-28 | Basic | | | firmware image |

## Micro-Star International Co., Ltd.

### MS-16S1

SMBIOS board name: `MS-16S1`. Platform: PS63 Modern 8RD, Intel Core i7-8565U.

| BIOS version | BIOS date | Tier | Knowledge | Live checks | Evidence |
|---|---|---|---|---|---|
| E16S1IMS.109 | 2019-07-26 | Live-tested | [ms-16s1-e16s1ims-109.txt](msi/ms-16s1-e16s1ims-109.txt) | A | firmware image; efivarfs; NVRAM store; setup menu video; preboot collector |

| Live check | Date | Revision | CPU | Memory | Compared |
|---|---|---|---|---|---|
| A | 2026-12-30 | 1.0 | Intel Core i7-8565U | 2 × 8 GB SK Hynix HMA81GS6CJR8N-VK at 2400 MT/s | uefictl, run as root, read all 3181 settings from the NVRAM store and efivarfs. The setup menu video shows the menus that open after Left Alt + Right Ctrl + Right Shift + F2, on all pages from Main to Save & Exit. The video shows 763 settings, and 757 of them with a readable value. 756 values agreed. For Boot Option #1, the setup menu adds the name of the drive to the value. The video does not show the pages of all PCI Express root ports or the settings that stay hidden. With the menus open, 758 of the 763 settings are visible or greyed out in the readout, and 5 have unknown visibility. The readout shows 48 more visible or greyed out settings that the comparison did not read in the video. A change of xDCI Support and SDIO Access Mode in the setup menu changed only these two values in the readout. |
