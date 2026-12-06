import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GObject from 'gi://GObject';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

/**
 * The top bar icon shown while Dropshade runs: a click toggles the terminal, a right click opens a
 * menu with the settings and the about dialog.
 */
const IndicatorButton = GObject.registerClass(
class DropshadeIndicatorButton extends PanelMenu.Button {
    _init(iconFile, {onToggle, onSettings, onAbout}) {
        super._init(0.5, 'Dropshade');
        this._onToggle = onToggle;
        // Spaced like the tray icons of the AppIndicator extension in its default compact mode.
        this.set_style('-natural-hpadding: 10px');
        this.add_child(new St.Icon({
            gicon: new Gio.FileIcon({file: iconFile}),
            style_class: 'system-status-icon',
            style: 'padding: 0; margin: 0',
        }));
        this.menu.addAction('Settings…', onSettings);
        this.menu.addAction('About Dropshade', onAbout);

        // The stock handler opens the menu on any button; only the secondary one should.
        if (this._clickGesture) {
            this.remove_action(this._clickGesture);
            this._clickGesture = new Clutter.ClickGesture();
            this._clickGesture.set_recognize_on_press(true);
            this._clickGesture.connect('recognize', gesture => this._onClick(gesture.get_button()));
            this.add_action(this._clickGesture);
        } else {
            // Before the click gesture, the button toggled its menu in vfunc_event; a handler on
            // the event signal runs first and stops it.
            this.connect('event', (_actor, event) => this._onEvent(event));
        }
    }

    _onEvent(event) {
        switch (event.type()) {
        case Clutter.EventType.BUTTON_PRESS:
            this._onClick(event.get_button());
            return Clutter.EVENT_STOP;
        case Clutter.EventType.TOUCH_BEGIN:
            this._onClick(Clutter.BUTTON_PRIMARY);
            return Clutter.EVENT_STOP;
        default:
            return Clutter.EVENT_PROPAGATE;
        }
    }

    _onClick(button) {
        if (button === Clutter.BUTTON_SECONDARY) {
            this.menu.toggle();
        } else {
            this.menu.close();
            this._onToggle();
        }
    }
});

export class Indicator {
    constructor(uuid, extensionDir, callbacks) {
        const iconFile = extensionDir.get_child('icons').get_child('dropshade.svg');
        this._button = new IndicatorButton(iconFile, callbacks);
        this._running = false;
        Main.panel.addToStatusArea(uuid, this._button);
        this._sessionId = Main.sessionMode.connect('updated', () => this._sync());
        this._sync();
    }

    set running(running) {
        this._running = running;
        this._sync();
    }

    destroy() {
        Main.sessionMode.disconnect(this._sessionId);
        this._button.destroy();
        this._button = null;
    }

    _sync() {
        this._button.visible = this._running && !Main.sessionMode.isLocked;
    }
}
