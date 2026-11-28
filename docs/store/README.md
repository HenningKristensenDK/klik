# Microsoft Store listing for Klik

Everything Partner Center asks for, in English and Danish, for Ranjith to paste. Written 2026.11.28 for Klik 1.2.0. Nothing here has been submitted.

| File | What |
|---|---|
| `listing-en.md` | English listing: description, short description, features, keywords, copyright, license, developed by, and the Properties page values (privacy URL, website, support, category) |
| `listing-da.md` | Danish listing, same fields |
| `screenshots.md` | Shot list of 7 screenshots, how to take them, captions in both languages |
| `scene.html` | A sample page with made-up data to take the screenshots on (`?da` for Danish) |
| `drafts/` | Draft mock-ups from the browser demo. Not Windows screenshots; do not upload |
| `logos/` | Store logo images (see below) |
| `check.py` | Checks every field against Partner Center's limits |
| `msix.md` | The MSIX package CI builds: sideload test, what to check, what Ranjith enters in Partner Center |
| `../../PRIVACY.md` | The privacy policy, English and Danish |

## Check the limits

```
python docs/store/check.py
```

It counts every text block, feature, keyword and caption, compares with the count written in the file and with Partner Center's limit, and fails on a mismatch, an overrun or an em-dash. `--fix` writes the real counts back after an edit. Last run 2026.11.28: PASS.

## Logos

Microsoft Learn (checked 2026.11.28) asks for different images on the two paths:

| Path | Asked for | What we have |
|---|---|---|
| MSIX (the path chosen in 164-KNW) | 1:1 app tile icon, 300 x 300, strongly recommended; otherwise the Store uses the icon in the package. Box art and poster art "do not apply to apps", only to games. | `logos/app-tile-300.png`: Klik's icon (`app/src-tauri/icons/app-icon.png`, 1024 x 1024, Ink Navy on transparent) scaled to 300 x 300. Ready. The MSIX package also needs its own logo set (`StoreLogo.png` 50 x 50, `Square44x44Logo.png`, `Square150x150Logo.png`, `Square310x310Logo.png`); all exist in `app/src-tauri/icons/`. |
| MSI/EXE (fallback) | 1:1 box art 1080 x 1080 or 2160 x 2160, required; 2:3 poster art 720 x 1080 or 1440 x 2160, recommended | `logos/box-art-1080-draft.png`: the same mark on white, kept in the top two thirds (the Store may lay text over the bottom third). **Draft: Henning approves it before use**, because the brand system retired the square tile for the app icon. **2:3 poster art: missing.** It needs a design: the mark and the name "Klik" in the top two thirds, no transparency, no extra logos or marketing text. [placeholder: Henning or the brand system makes it, only if the EXE path is used] |

Known limit: the navy mark on a transparent background is hard to see on the Store's dark theme (SPEC section 2 notes the same for dark taskbars). If Henning wants it, a 300 x 300 tile with a white variant or a white backing fixes that; it is a brand decision, so it is not made here.

## Before Ranjith submits

- [ ] Reserve the name "Klik" in Partner Center ([placeholder] whether it is free, 164-KNW).
- [ ] This PR merged, so the privacy policy URL works.
- [ ] Windows screenshots taken per `screenshots.md`, both languages.
- [ ] Placeholders filled: company phone and address, support email if wanted, CVR in `PRIVACY.md`.
- [ ] Sideload test of `Klik.msix` passed on Windows (`msix.md`, What to check).
- [ ] Partner Center identity set as repository variables and a release built with it (`msix.md`).
- [ ] If the Claude extension (`klik-mcp`) is not tested with the Store install, nothing in the listing promises it; only `PRIVACY.md` mentions it, as optional.
