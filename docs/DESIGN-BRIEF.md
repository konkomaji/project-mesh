# Design Brief: Betar

I wrote this brief for Betar's visual and interaction design. Hand it to a designer, or paste
it into a design tool, whole. I made it self contained on purpose. Nobody needs to read the
rest of the repo to start work.

I pivoted Betar in October 2026. It is no longer a disaster-safety app. It is now a
censorship-resistant social and chat platform. Nobody can ban an account or remove a post,
because there is no server to pressure or subpoena. My inspiration is Bitchat, Jack Dorsey's
Bluetooth-mesh messenger. I built Betar for Gen Z, for journalists, for activists, and for
anyone who wants real freedom of speech.

On 2026-10-31 I locked Civic Calm (Concept D), one of 4 visual-direction concepts. **Civic Calm
is superseded.** The current design is the 2026-12-04 redesign in section 0. Sections 1 to 10 are
the October brief. Parts of them that the redesign replaced are marked "Superseded".

---

## 0. Current design, 2026-12-04

This section is the current design. If it conflicts with a later section, this section is
correct. The redesign was built in the app on 2026-12-03 and 2026-12-04. It builds and passes
lint. It has not run on a phone yet.

### 0.1 Principles

There are nine principles, in order. If two principles conflict, the earlier one wins.

1. **Safe by default, never a setting.** Every chat is end-to-end encrypted. No setting lowers
   protection. If a choice trades safety for convenience, the safe side is the default.
2. **Honest, always.** Betar never claims more than it can do. A post says when it is public and
   permanent. Network status shows the real state, including "No one nearby".
3. **Content first, controls quiet.** Posts and messages own the screen. Controls are
   monochrome. Color shows meaning (status, transport, you). Color is not decoration.
4. **Ask at the moment of need.** The app asks for each permission the first time a feature
   needs it, with one plain sentence and one "Continue" button.
5. **Calm, not compulsive.** There is no ranking algorithm. The feed is newest first and ends with
   "You're all caught up". There are no like counts, view counts, streaks or badges, except a
   mark for unread chats.
6. **Familiar where it helps.** Feed rows, the composer and the chat thread use shapes that
   people know from X and Instagram. The new ideas (mesh, rooms, notes, keys) are the only new
   things to learn.
7. **Native to Android.** Betar uses Material 3 components where people expect them, edge-to-edge
   layout, predictive back, the system font size and TalkBack. Apple gives the philosophy only,
   not its fonts, symbols or chrome.
8. **Every touch answered, gently.** Every tap gets a visible response. Motion is short and
   soft. The app follows the system "Remove animations" setting.
9. **The signal keeps going.** The one brand idea is a radio signal that does not stop. It
   appears in the logo, the network status, the send animation and empty states, and nowhere
   else.

Testable rules follow from these principles. Examples: no analytics, crash-reporting or ad SDKs.
No phone number, email or real-name field. The 6-character ID shows next to every name. Read
receipts and typing indicators are off by default. Tap targets are 48dp or larger.

### 0.2 Palette

A near-neutral base lets content lead. There is one accent and a strict code for meaning.

| Role | Light | Dark | Use |
|---|---|---|---|
| Background | `#FFFFFF` | `#000000` | Screen |
| Grouped background | `#F2F2F7` | `#000000` | Settings, You, grouped lists |
| Cell, sheet | `#FFFFFF` | `#1C1C1E` | Grouped cells, sheets, menus |
| Text primary | `#0B0B0C` | `#FFFFFF` | |
| Text secondary | `#6C6C70` | `#98989F` | Metadata, timestamps |
| **Accent (signal)** | `#0A7A5A` | `#3DD9A4` | The main action, mesh, links, the active tab |
| Accent soft | `#E2F2EB` | `#0F2E25` | Active-tab pill, tonal buttons |
| Relay | `#4F5BD5` | `#8F98FF` | Content that came over the internet |
| You | `#B4500B` | `#FF9F4A` | Your own name in the feed |
| Warning | `#A15C00` | `#F5B83D` | Caution and unverified states, always with an icon |
| Danger | `#D7322C` | `#FF6961` | Wipe, delete, key changed, real errors |

Use the accent only for the one main action on a screen and for live signal. Never show status
with color alone: add an icon or a word. Caution messages are amber (Warning). Real errors stay
red. There is also a high-contrast theme.

### 0.3 Type

The font is **Geist** (SIL OFL 1.1). The APK bundles it as a variable font. The fallback is the
system sans. IDs use the system monospace face.

Sizes follow Instagram on Android. These values come from measuring the Instagram app, not from
a published specification. There is no in-app text-size setting. The app follows the system font
size, and every layout must work at 130% system scale.

| Use | Size / line height (sp) | Weight |
|---|---|---|
| Large screen title | 28 / 34 | 700 |
| Sheet or card title | 20 / 26 | 700 |
| Section title | 17 / 22 | 600 |
| Names, emphasis | 15 / 20 | 600 |
| Post text, body | 14 / 20 | 400 |
| List row title, chat bubble | 15 / 21 | 400 |
| Secondary lines, metadata | 13 / 18 | 400 |
| Captions, timestamps | 12 / 16 | 400 |
| Buttons | 15 (16 full width) | 600 |
| Tab labels | 12 | 500 (600 when active) |

Section headers use sentence case. They are never in tracked capitals.

### 0.4 Shape and space

- Radii: 8 (small tags), 14 (inputs), 18 (images, the note box, chat bubbles), 22 (grouped
  cards in settings), 28 (sheets, dialogs). Pills, avatars and buttons are fully round.
- A 4dp grid. The screen margin is 16dp. Tap targets are 48dp or larger.
- Feed posts are rows with hairline dividers. They are not cards.

### 0.5 Structure

- **Three tabs: Feed, Chats, You.** They sit in a full-width bottom bar. Each tab has an icon and
  a label. A soft accent pill marks the active tab.
- **No FAB.** Create actions are in the top bar: new post on Feed, new chat on Chats.
- **Nearby is not a tab.** A signal pill in the tab header shows the mesh state. Tap it to open
  Nearby.
- **Community Notes stay with the post.** A post's ⋯ menu shows "Add a note" first.
- **One shared My code page.** It shows your QR code and your ID. The Relay Dots mark sits at the
  centre of the QR.
- **Removed:** voice notes, language selection, the Bengali strings, the Nearby tab and the old
  mesh ribbon.

### 0.6 Logo

The logo is **Relay Dots**. It has three dots (phones) and two arcs. Each arc carries the signal
one hop to the next dot. No dot is the centre. This is how the mesh works. The mark uses one
stroke weight, so it stays clear at 24dp and as a monochrome icon. The wordmark always pairs
"Betar" with বেতার.

Status: the app shows Relay Dots on the My code page. The launcher icon still uses the old wire
mark (section 7).

### 0.7 Voice

Plain, warm and direct. Use short sentences and verbs on buttons ("Post", "Send", "Scan code").
Say what happened and what to do next. Never make safety sound bigger than it is.

### 0.8 What this section replaces

- Section 1: the tagline is now "Social and chat that keeps working, no matter who tries to shut
  it off."
- Section 5, rule 4: red is not reserved for panic wipe only. Red is for destructive actions, key
  changes and real errors. Caution is amber.
- Section 5, rule 6: body text is 14sp, not 16sp. Layouts must work at 130% system scale.
- Section 5, rule 7: Betar needs Android 12 (API 31) or later. It no longer targets the cheapest
  phones. Restrained motion still applies.
- Section 6: Civic Calm and Noto Sans.
- Section 7: the wire mark.
- Section 8: the five-destination tab bar.
- Section 9: the voice-note control, the Notes tab and the in-app light and dark switch.

---

## 1. What Betar is

Betar moves messages and posts phone to phone over Bluetooth and Wi-Fi Direct. A post or a
message hops from phone to phone until it reaches people nearby, or until a phone with internet
access bridges it to the wider network. There is no server anywhere, no account, no login, and
no phone number.

The whole design serves one sentence:

> **Betar. Say it. Nobody can take it down.**

(Superseded tagline. See section 0.8.)

I built Betar for:

- **Journalists and activists** who need to publish and talk without a platform that can ban
  them or a government that can pressure a server.
- **Gen Z users** who want a social feed and real chat, without a company controlling either.
- **Anyone under an internet shutdown or a platform ban**, who still has Bluetooth and a phone
  nearby.

The tone is confident and plain. This is a tool for people who want to speak freely and stay
safe while they do it. It is not a disaster app, and it carries no safety-infrastructure
framing.

## 2. The name

*Betar* (বেতার) is Bengali for wireless. Literally *be-* (without) and *tar* (wire).

It honours Jagadish Chandra Bose. In November 1895, in Calcutta, he sent radio waves through
two walls and a seated man's body to ring a bell and set off gunpowder in the next room. That
was a public demonstration of wireless transmission before Marconi's. He worked at millimetre
wavelengths a century before ordinary phones got there. He refused to patent any of it, because
he thought the work belonged to everyone.

Betar is open source under AGPL-3.0. I built it on the same idea, 130 years later.

Put the tribute on the About screen. Write it warmly and short. Do not overclaim. He
demonstrated wireless publicly before Marconi and gave it away unpatented. Do not write that he
invented radio. That claim is genuinely contested, and I do not make claims I cannot back.

## 3. How to frame this app

### Say what it is, plainly

Betar is a censorship-resistant social and chat platform. Say that directly, in the store
listing, the onboarding screens, and the About page. Do not euphemize censorship, free speech,
or government bans. This product's whole point is standing against them.

### Chat and Feed are both first-class

Betar carries two kinds of communication, and neither one is secondary:

- **Chats** is for direct messages, groups, and passphrase channels.
- **Feed** is for public posts in geohash-scoped rooms (see section 9).

Put both in the bottom tab bar, each with equal visual weight. Do not bury either one inside
a menu.

### Words to use

free speech, censorship-resistant, no server to ban, nobody can take it down, works without
the internet, local mesh, bridged, encrypted, carried.

### Words to avoid

Avoid vague euphemisms for what this app actually does. Do not write "connectivity solution"
when you mean "censorship resistance." Say the real thing.

### Credit

Add a short footer line on the About screen and in this repository's `README.md`:
**Developed by [Konko Maji](https://konkomaji.com/)**. I reversed my own earlier
no-developer-byline rule. Credit me by name now, every time, with that link.

## 4. Who uses it

- Gen Z users who already know Instagram and X, and expect a feed, a composer, and a chat
  list to look and feel familiar.
- Journalists and activists who need real E2E encryption and a panic wipe, and who read the
  Nearby screen's mesh status as a safety signal, not a novelty.
- Regular people in an internet shutdown, who have never used a mesh app before and need the
  app to work the first time with no account and no tutorial they must read.
- A wide range of reading ability. I do not require literacy to send a post, send a message,
  or trigger the panic wipe.

## 5. Hard constraints

1. **No onboarding friction.** No signup, no account, no email, no phone number, no login.
   Betar generates a keypair in the background. Install to first post takes under 30 seconds.
2. **Offline is the normal state.** No screen waits on a network. Betar shows no "no internet"
   error, because offline is the expected condition, not a failure.
3. **Delivery status must be honest.** A post or message travels when phones happen to meet.
   That can take minutes or hours. Never show a checkmark that implies guaranteed delivery.
   Build a 4-state indicator:

   | State | Means |
   |---|---|
   | Waiting | Still on your phone, nobody nearby yet |
   | Local | Reached phones in Bluetooth/Wi-Fi Direct range |
   | Bridged | Reached a Nostr relay through someone's internet connection |
   | Confirmed | The recipient's device acknowledged it |

4. **(Superseded, see section 0.8.) One reserved danger colour.** Reserve a single colour for the panic wipe control and
   destructive confirmations only. Never use it for errors, decoration, or anything else. This
   is a safety rule, not a style preference.
5. **Never rely on colour alone.** Every state uses at least two of colour, shape, icon, and
   text. Colour blindness must never hide a state.
6. **Accessibility (type sizes superseded, see section 0.8).** Touch targets 48dp or larger. Body text 16sp minimum. Layouts survive
   200 percent font scaling.
7. **Cheap phones (superseded, see section 0.8).** Keep motion restrained. Avoid heavy blur and large uncompressed images.
   Keep the install size small. Honour the system reduce-motion setting.
8. **Image posts are thumbnail-only over the mesh.** A post with an image carries a small,
   lossy, EXIF-stripped thumbnail over Bluetooth/Wi-Fi Direct. The full-resolution image
   uploads only once a relay bridge exists. A mesh-only user who never reaches a relay sees
   the thumbnail only. Show this distinction visibly on the image, do not hide it.
9. **The Feed has no ranking algorithm.** Feed order is reverse-chronological, always. There
   is no server to run a ranking engine on, and I do not want one. Do not design a "For You"
   sort, ever.
10. **Location sharing in a chat is one-shot only.** A user can share their current location
    once, inside a specific chat thread, sent only through that thread's encrypted channel.
    Betar has no continuous live-location-tracking feature. Do not design a "share live
    location" toggle, that feature does not exist yet and needs its own safety design first.

## 6. Design system (superseded, see section 0)

**Locked: Civic Calm**, decided 2026-10-31. Warm, soft, mainstream-friendly, muted neutral
palette (sage, warm cream, soft charcoal, one gentle accent), generous whitespace, calm rounded
shapes, gentle elevation. Built to feel like a trustworthy civic service, not a hacker tool or a
protest app, so a wider range of people, not just activists, feel safe using it. Full spec and
a working mobile mockup are in the `betar` repo at
[`docs/design-concepts/betar-design-D-civic-calm.html`](https://github.com/konkomaji/betar/blob/main/docs/design-concepts/betar-design-D-civic-calm.html).
The other 3 concepts considered and not picked:

- **Ground Signal**: dark, terminal and mesh-radio aesthetic, one signal-green accent.
- **Open Wire**: bright, familiar to Instagram/X users, keeps Betar's existing brand blue
  `#4BA3E0`.
- **Samizdat**: editorial, zine, underground-press aesthetic, high contrast, one loud accent.

The locked system needs:

1. A full light and dark theme.
2. A type scale with a 16sp body base.
3. A reserved danger colour, used only for the panic wipe control (see section 5, rule 4).
4. Noto Sans as the base font. The app ships English-only for now (Bengali paused, not
   dropped, see `docs/LOCALIZATION-UX.md`), so Noto Sans Bengali is not a current packaging
   requirement, but Noto Sans was picked specifically because it covers Bengali too, so no
   font swap is needed if Bengali ships later.

## 7. The logo (superseded, see section 0.6)

The mark is designed and locked. Files are in `docs/assets/`.

| File | Use |
|---|---|
| `betar-logo.svg` | Primary mark |
| `betar-logo-compact.svg` | 24dp and below |
| `betar-logo-mono.svg` | Single colour, takes `currentColor` |

It is a solid field with a wire cut clean out of it, broken in the middle. The wire is present
only as its own absence, which is what the name means.

## 8. Information architecture (superseded, see section 0.5)

5 destinations in the bottom tab bar.

1. **Feed**, geohash-scoped public rooms (see section 9)
2. **Nearby**, who and what is in mesh range right now, and whether a relay bridge is active
3. **Chats**, direct messages, groups, and passphrase channels
4. **Notes**, Community Notes attached to posts, open to rate and reply
5. **Profile**, identity, settings, and the panic wipe control

## 9. Screens

### Onboarding

1. One illustrated panel, plain language, no reading requirement to proceed: "Betar works
   with no account. Your phone talks to nearby phones directly, and bridges to the wider
   network when it can."
2. Nickname, optional and skippable. Betar auto-generates one.
3. Permissions explained in plain language, then the system dialogs.

### Feed

4. Current geohash room, with a visible room indicator (for example `#block`, `#city`,
   `#region`) and a control to change precision or join another room.
5. Post composer: text, an optional image attachment (thumbnail preview, full-resolution
   notice per rule 8 in section 5), and an optional geohash tag.
6. Post detail screen, with the attached Community Notes fact-check UI: existing notes, their
   helpful/not-helpful rating, and a control to add a new note.

### Nearby

7. Mesh status screen: local peers in range, hop count, and whether a relay bridge is
   currently active for this cluster.

### Chats

8. Conversation list, with delivery state and conversation type on each row.
9. Chat thread, with a one-shot "share my location" action (rule 10 in section 5). (Superseded:
   the voice-note control is removed.)
10. New conversation: scan a code, join a channel by passphrase, or start a group.

### Notes (superseded: notes stay with each post, see section 0.5)

11. Feed of posts with open or recent Community Notes, for users who want to review and rate
    notes directly rather than finding them inline in the Feed.

### Profile

12. Identity card: nickname, scannable code, copy action.
13. Privacy: panic wipe, with a hold-to-confirm gesture.
14. Appearance: light, dark, follow system. (Superseded: the design follows the system theme,
    with no in-app switch. The app screen is not restyled yet.)

### Documents

Design these as real, final, readable pages. Use no placeholder text.

15. **Privacy policy.** State plainly: Betar collects nothing, there is no server, nothing a
    user writes is sent anywhere Betar controls. Cover what the mesh layer can see, what the
    relay bridge can see, and how to erase everything.
16. **Terms of use.** Short. Acceptable use, no warranty, community maintained.
17. **Safety and limits.** Delivery is best-effort. Image posts are thumbnail-only until
    bridged. Location sharing is one-shot only. Betar's security has not had an independent
    audit yet.
18. **About Betar.** What it is, in 3 sentences. The Bose tribute. The licence. The
    repository link. **Developed by [Konko Maji](https://konkomaji.com/)**.

## 10. Deliverables

1. A locked design system: one theme pair (light and dark), the type scale, and every
   component state.
2. Every screen in section 9, at phone size, in both themes.
3. Component specs for the 4-state delivery indicator, the Community Notes rating control,
   and the mesh-status indicator.
4. Empty, error, and low-battery states for every screen.
5. All document pages, with real final copy.

Developed by [Konko Maji](https://konkomaji.com/)
