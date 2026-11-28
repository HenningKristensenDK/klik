# Store screenshots: shot list

Seven screenshots that show what Klik saves: one drag to a marked screenshot on the clipboard. Take them with Klik 1.2.0 itself on Windows. Shots 1 to 6 are the set; shot 7 is optional.

## Rules (Microsoft Learn, "Add app screenshots, images, and trailers for MSIX apps", checked 2026.11.28)

- PNG, landscape, 1366 x 768 or larger, max 50 MB. Take them at **1920 x 1080** (a 1920 x 1080 monitor at 100 % scaling) or **2560 x 1440**. Use one size for the whole set.
- Keep Klik's frame, markings and toolbar in the **top two thirds** (above y 720 on 1920 x 1080, above y 960 on 2560 x 1440). The Store may lay text over the bottom third.
- No logos, icons or marketing text added on top. The caption goes in Partner Center's caption field (max 200 characters), not on the image.
- Upload each language's set on its own listing page. English captions with the English set, Danish with the Danish set.
- Order in Partner Center: 1 to 7, as below.

## How to take them

1. **Scene.** Open `docs/store/scene.html` in Edge, full screen (`F11`). It holds sample data only: no client names, no real people, no email addresses. Add `?da` to the address for the Danish scene (`scene.html?da`).
2. **Klik's language.** Klik follows the Windows display language. Take the English set under an English Windows display language and the Danish set under Danish. [placeholder: who has an English Windows user to take the English set; Henning's PC runs Danish.]
3. **Desktop.** A plain wallpaper, no desktop icons, notifications off (Do not disturb). The taskbar may show, but with no personal items in view.
4. **Capture.** Do the Klik steps below, then press `Win+PrtScn`. Windows saves the whole screen, Klik's editor included, in `Pictures\Screenshots`. Klik leaves `PrtScn` to Windows, so it does not get in the way. During a long screenshot Klik hides itself from captures, so take shot 4 after the capture, in the editor.
5. **Check** each PNG: size, nothing personal in view, the frame and toolbar above the bottom third.

## The shots

| # | Shows | Scene and steps | Must be in view |
|---|---|---|---|
| 1 | One drag, numbered arrows, on the clipboard | Scene top: "Approval flow". `Ctrl+Alt+K`, drag a frame round the approval flow card with a little margin (about x 190 to 800, y 185 to 625 on 1920 x 1080). Press `A`, draw three arrows to "Submit", "Review" and "Approve". Wait until Done reads "✓ Copied" and capture. | Frame with size label, arrows 1, 2, 3, toolbar with numbered arrow active, "✓ Copied" |
| 2 | Highlighter and arrow with comment | Same scene, the "Budget" card. Frame it. Highlight the "Forecast" row with the highlighter (`M`, gold). Press `K`, drag from empty space to the row and type "Check before Friday" (Danish: "Tjek før fredag"), Enter. | Gold highlight, comment box with arrow |
| 3 | Text box | Frame the "Site photos" card. Press `T`, click top left in the frame, type "Ready for review" (Danish: "Klar til gennemsyn"), Enter. Pick the text box and drag its corner to make it larger, then click elsewhere. Add one numbered arrow. | Navy rounded text box, one numbered arrow |
| 4 | Long screenshot | Scroll the scene to "Interface register". `Ctrl+Alt+K`, frame the table (top of the screen to about y 650), turn the wheel down 6 to 10 steps, then click once to open the tall image in the editor. Add two numbered arrows and a highlight on rows far apart. Scroll the editor so a section break shows. | The tall view with its scroll bar, the size label with a height over 1080, markings, crop handles |
| 5 | Crop | Frame a card with generous space around it. Drag the bottom-right crop handle inwards and hold the mouse button while you press `Win+PrtScn`. [placeholder: if `Win+PrtScn` does not fire while the mouse button is held, release first and capture right after; the handles stay visible.] | The 8 crop handles, the frame smaller than the first selection |
| 6 | Gallery | Take 8 to 12 screenshots of the scene first, some marked. Open the gallery (`G` in the editor, or "Gallery" in the right-click list on the Klik icon). Hide the pin line with its x only if Klik is already pinned. | The grid of screenshots with dates, "New screenshot" with `Ctrl+Alt+K` |
| 7 | Optional: pasted where you work | After shot 1, open a new Outlook email to a made-up address (for example `team@example.com`) and press `Ctrl+V`. Capture the email window. Use only if it reads as Klik's result, not as an Outlook ad. | The marked screenshot inside the email body |

Sizes: all shots 1920 x 1080 (or all 2560 x 1440). A long screenshot (4) is still one screen capture of the editor, so it has the same size as the others.

## Captions, English (max 200 each)

| # | Caption | Chars |
|---|---|---|
| 1 | `One drag and the screenshot is on your clipboard. Numbered arrows count 1, 2, 3 by themselves.` | 94 |
| 2 | `Highlight what matters and add a comment. Every marking updates the clipboard at once.` | 86 |
| 3 | `Write in a text box. Drag its corner to make it any size.` | 57 |
| 4 | `Turn the mouse wheel for a long screenshot. Klik stitches one tall image you can mark.` | 86 |
| 5 | `Crop by dragging the handles on the frame. No new screenshot needed.` | 68 |
| 6 | `All your screenshots in the gallery. Click one to mark it again, or drag it into Teams or Outlook.` | 98 |
| 7 | `Paste with Ctrl+V in Teams, Outlook or Word. No save dialog, no copy button.` | 76 |

## Captions, Danish (max 200 each)

| # | Billedtekst | Tegn |
|---|---|---|
| 1 | `Ét træk, og dit screenshot ligger i udklipsholderen. Pile med nummer tæller selv 1, 2, 3.` | 89 |
| 2 | `Markér det vigtige, og tilføj en kommentar. Hver markering opdaterer udklipsholderen med det samme.` | 99 |
| 3 | `Skriv i en tekstboks. Træk i hjørnet for at gøre den større eller mindre.` | 73 |
| 4 | `Drej på musehjulet for et langt screenshot. Klik syr ét højt billede sammen, som du kan markere.` | 96 |
| 5 | `Beskær ved at trække i håndtagene på rammen. Intet nyt screenshot.` | 66 |
| 6 | `Alle dine screenshots i galleriet. Klik på et for at markere det igen, eller træk det ind i Teams eller Outlook.` | 112 |
| 7 | `Indsæt med Ctrl+V i Teams, Outlook eller Word. Ingen gem-dialog, ingen kopiér-knap.` | 83 |

## Draft mock-ups (not real Windows screenshots)

`drafts/` holds mock-ups rendered from Klik 1.2.0's browser demo (`cd app && npm run build && npx vite preview`, driven by Playwright in Edge at 1920 x 1080), English and Danish UI. They show the real editor and gallery code on the demo desktop, not Windows and not `scene.html`, so **do not upload them**. Use them to agree on framing and markings before the Windows shots are taken.

| Draft | Shot | Note |
|---|---|---|
| `draft-en-1-arrows.png`, `draft-da-1-arrows.png` | 1 | Three numbered arrows, Done reads "✓ Copied" |
| `draft-en-2-comment.png`, `draft-da-2-comment.png` | 2 | Gold highlight and a comment |
| `draft-en-3-textbox.png`, `draft-da-3-textbox.png` | 3 | Text box at default size and one arrow |
| `draft-en-4-long.png`, `draft-da-4-long.png` | 4 | The demo long screenshot reopened in the tall view, no markings yet. In the tall view the toolbar sits at the bottom of the screen, in the bottom third; the image above it carries the message, so this is accepted |
| `draft-en-6-gallery.png`, `draft-da-6-gallery.png` | 6 | Gallery with the demo's three pictures and the pin line; the Windows shot should show 8 to 12 |

Shot 5 (crop, mid-drag) and shot 7 (pasted in Outlook) have no draft.
