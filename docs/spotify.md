# Connect Spotify in the browser

JSync can follow the song playing on a Spotify account, including playback on a connected device. It reads the current track and position. You supply the timed text.

## Connect

1. Create a Web API app in the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard). See Spotify’s [account requirements](https://developer.spotify.com/documentation/web-api/tutorials/getting-started).
2. In JSync, open **Sources**. Copy the displayed redirect URI into the app settings exactly, including the path and trailing slash. Use HTTPS for a hosted site. Spotify accepts [loopback addresses](https://developer.spotify.com/documentation/web-api/concepts/redirect_uri) for local development.
3. Enter the app’s public **Client ID** and choose **Connect Spotify**. Never enter a client secret. Sign in before opening captions because authorization reloads the page.
4. Once the intended song appears, import its Japanese captions. Add an English translation if available. JSync associates those captions with the current track ID and hides them when the song changes.
5. Choose **Return to preview** to stop checking Spotify and discard the connection. To revoke the app’s authorization, remove it from your [Spotify account](https://www.spotify.com/account/apps/).

## Timing and data

The browser uses [Authorization Code with PKCE](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow) and requests only `user-read-currently-playing`. The temporary authorization state is kept in per-tab session storage during the redirect. Access and refresh tokens stay in memory.

The [Currently Playing endpoint](https://developer.spotify.com/documentation/web-api/reference/get-the-users-currently-playing-track) supplies the active song, `progress_ms` and `is_playing`. The browser normally checks every four seconds while playing and every eight seconds while paused. It estimates the position between checks, so pauses and seeks may take a few seconds to appear. It suspends polling while the page is hidden.

Spotify’s [developer policy](https://developer.spotify.com/policy) restricts synchronizing recordings with visual media. API authorization does not grant permission to distribute recordings, lyrics or synchronized content.
