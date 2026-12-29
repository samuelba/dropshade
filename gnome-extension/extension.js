import Meta from 'gi://Meta';
import Shell from 'gi://Shell';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {AppSettings} from './app-settings.js';
import {ShellService} from './dbus.js';
import {Dropdown} from './dropdown.js';
import {Indicator} from './indicator.js';
import {AppLauncher} from './launcher.js';

const SHORTCUT_KEY = 'toggle-shortcut';
const START_HIDDEN_KEY = 'start-hidden';

export default class DropshadeExtension extends Extension {
    enable() {
        this._settings = this.getSettings();
        this._appSettings = new AppSettings(this._settings);
        this._dropdown = new Dropdown(this._appSettings);
        this._indicator = new Indicator(this.uuid, this.dir, {
            onToggle: () => this._toggle(),
            onSettings: () => this._openSettings(),
            onAbout: () => this._openAbout(),
        });
        this._launcher = new AppLauncher(this._settings, {
            downloadUrl: `${this.metadata.url}/releases/latest`,
            onWindow: (window, client) => {
                this._dropdown.attach(window, client);
                this._indicator.running = true;
            },
            onExit: () => {
                this._dropdown.detach();
                this._indicator.running = false;
            },
        });
        const window = this._launcher.findWindow();
        if (window)
            this._dropdown.adopt(window, this._launcher.client);
        this._indicator.running = this._launcher.running;
        Main.wm.addKeybinding(
            SHORTCUT_KEY,
            this._settings,
            Meta.KeyBindingFlags.IGNORE_AUTOREPEAT,
            Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW,
            () => this._toggle());
        this._service = new ShellService({
            toggle: () => this._toggle(),
            show: () => this._show(),
            hide: () => this._dropdown.hide(),
            toggleMaximize: () => this._dropdown.toggleMaximize(),
            launchHidden: () => this._launchHidden(),
            isManaged: () => this._dropdown.attached,
            startHidden: {
                get: () => this._settings.get_boolean(START_HIDDEN_KEY),
                set: value => this._settings.set_boolean(START_HIDDEN_KEY, value),
            },
        });
        if (this._settings.get_boolean(START_HIDDEN_KEY) && !this._launcher.running)
            this._afterStartup(() => this._launchHidden());
    }

    _launchHidden() {
        this._launcher.launch({hidden: true});
        this._indicator.running = this._launcher.running;
    }

    disable() {
        Main.layoutManager.disconnectObject(this);
        Main.wm.removeKeybinding(SHORTCUT_KEY);
        this._service.destroy();
        this._launcher.destroy();
        this._indicator.destroy();
        this._dropdown.destroy();
        this._appSettings.destroy();
        this._appSettings = null;
        this._service = null;
        this._launcher = null;
        this._indicator = null;
        this._dropdown = null;
        this._settings = null;
    }

    _toggle() {
        if (Main.overview.visible)
            Main.overview.hide();
        if (this._dropdown.attached)
            this._dropdown.toggle();
        else
            this._launch();
    }

    /** An app started hidden has no window yet; it opens one when asked to show. */
    _launch() {
        if (this._launcher.running)
            this._appSettings.showApp();
        else
            this._launcher.launch();
    }

    /** Waits for the log-in animation, so that starting the app does not slow it down. */
    _afterStartup(callback) {
        if (!Main.layoutManager._startingUp) {
            callback();
            return;
        }
        Main.layoutManager.connectObject('startup-complete', () => {
            Main.layoutManager.disconnectObject(this);
            callback();
        }, this);
    }

    _openSettings() {
        if (Main.overview.visible)
            Main.overview.hide();
        this._appSettings.openSettings();
    }

    _openAbout() {
        if (Main.overview.visible)
            Main.overview.hide();
        this._appSettings.openAbout();
    }

    _show() {
        if (this._dropdown.attached)
            this._dropdown.show();
        else
            this._launch();
    }
}
