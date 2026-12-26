# Privacy

This page covers PixelPerch's custom enhanced build in this repository, based on
Rover1218/PixelPerch 1.3.0.

**In short:** PixelPerch has no account, no advertising and no tracking. Neither
the original author Rover1218 nor this custom build's maintainer receives any
information about you. What the app keeps stays on your PC.

## What the app uses on your PC

| What | What for | Kept |
|---|---|---|
| What you copy | the clipboard history | at most 200 items unless you choose another number, until you delete them |
| Your notifications, if Windows gives it access | to show them in the island | not saved |
| Which app is in front and which run behind it | screen time: names of apps and minutes | at most 14 days |
| Wi-Fi networks nearby, when you open their list | to show and join them | not saved |
| What plays on your PC | the music tab and lyrics lookup | not saved |
| Notes and reminders you write | to show them and remind you | until you delete them; reminders until a week after their time |
| The link of each calendar you follow | to show its events | until you remove it, encrypted for your Windows account; events are not saved |
| Files you put on the shelf | to drag them out again | only where they are, not the files |
| Screenshots you take, wallpapers you pick | to show and use them | until you delete them |
| The last things you opened from Search | to offer them again | the last 10 |

All of it is in the app's own data folder (`data\` next to the exe), and so are
your settings, including the place you typed for the weather.

## What goes online

| Service | When | What it gets |
|---|---|---|
| [Open-Meteo](https://open-meteo.com) | in the Widgets tab, once you typed a place | that place |
| [Wallhaven](https://wallhaven.cc), [Picsum](https://picsum.photos), [Bing](https://www.bing.com) | in the Wallpapers tab, and once a day with "Daily" on | the section you look at |
| [LRCLIB](https://lrclib.net), [NetEase Cloud Music](https://music.163.com), [Kugou Music](https://www.kugou.com), [QQ Music](https://y.qq.com) | while music plays with lyrics lookup enabled | the song's title and artist |
| Your calendar's service (Google Calendar, Outlook, Todoist) | every half hour, once you pasted a calendar's link in Settings | a request for that calendar, by its link |
| Google | only when you pick "Search the web for …", in your browser | the words you typed |
| GitHub | only when you open the Releases page (including the Settings "Check for updates" button, which opens it in your browser) | a request for the latest release page |

As with any website, these services see your internet address, and their own
privacy rules apply. Nothing is sold or given to anyone else.

## What you can do

- Switch off any tab in **Settings, Tabs**. Screen time and notifications stop
  with theirs; the clipboard history has its own switch in Settings.
- Take back access to notifications in Windows' Settings, under Privacy &
  security, Notifications.
- Delete single entries or everything in each tab, or delete the data folder.

## Questions

[Open an issue](https://github.com/huuohuo/pixelperch/issues). Don't put anything
private in it: everyone can read it.
