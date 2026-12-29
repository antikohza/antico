import Cocoa
import Carbon
import UserNotifications
import WebKit

private enum AnticoConfig {
    static let hubHost = "127.0.0.1"
    static let hubPort = 8780
    static let hubBaseURL = URL(string: "http://127.0.0.1:8780")!
    static let popoverURL = URL(string: "http://127.0.0.1:8780/?mode=popover")!
    static let healthURL = URL(string: "http://127.0.0.1:8780/healthz")!

    static let popoverSize = NSSize(width: 380, height: 620)
    static let hubWindowSize = NSSize(width: 1160, height: 740)
    static let hubMinSize = NSSize(width: 860, height: 560)

    static let bgColor = NSColor(srgbRed: 10.0 / 255.0, green: 10.0 / 255.0, blue: 10.0 / 255.0, alpha: 1.0)
    static let cardColor = NSColor(srgbRed: 20.0 / 255.0, green: 20.0 / 255.0, blue: 20.0 / 255.0, alpha: 1.0)
    static let borderColor = NSColor(srgbRed: 38.0 / 255.0, green: 38.0 / 255.0, blue: 38.0 / 255.0, alpha: 1.0)
    static let inkColor = NSColor(srgbRed: 250.0 / 255.0, green: 250.0 / 255.0, blue: 250.0 / 255.0, alpha: 1.0)
    static let mutedColor = NSColor(srgbRed: 163.0 / 255.0, green: 163.0 / 255.0, blue: 163.0 / 255.0, alpha: 1.0)

    static var homeDir: String {
        FileManager.default.homeDirectoryForCurrentUser.path
    }
    static var anticoBinary: String {
        "\(homeDir)/.local/bin/antico"
    }
    static var employeeAppBinary: String {
        "\(homeDir)/.local/bin/antico-app"
    }
    static var logDir: String {
        "\(homeDir)/.antico/logs"
    }

    static func isLoopbackHubURL(_ url: URL?) -> Bool {
        guard let url = url, let scheme = url.scheme?.lowercased(), let host = url.host?.lowercased() else {
            return false
        }
        if scheme != "http" { return false }
        let port = url.port ?? 80
        return host == hubHost && port == hubPort
    }
}

private enum ConnectionState: Equatable {
    case waking
    case connected
    case warning
    case missingBinary
    case offline
}

// MARK: - Monochrome Twin-Ring Vector Drawing

private func drawTwinRingMark(in rect: NSRect, stroke: NSColor, fillDot: NSColor, lineWidthScale: CGFloat = 1.0) {
    let size = min(rect.width, rect.height)
    let cx = rect.midX
    let cy = rect.midY
    let scale = size / 32.0

    let ringRadius = 6.2 * scale
    let offset = 4.6 * scale
    let leftCenter = NSPoint(x: cx - offset, y: cy)
    let rightCenter = NSPoint(x: cx + offset, y: cy)

    stroke.setStroke()

    let leftRing = NSBezierPath(ovalIn: NSRect(
        x: leftCenter.x - ringRadius,
        y: leftCenter.y - ringRadius,
        width: ringRadius * 2,
        height: ringRadius * 2
    ))
    leftRing.lineWidth = max(1.0, 1.45 * scale * lineWidthScale)
    leftRing.stroke()

    let rightRing = NSBezierPath(ovalIn: NSRect(
        x: rightCenter.x - ringRadius,
        y: rightCenter.y - ringRadius,
        width: ringRadius * 2,
        height: ringRadius * 2
    ))
    rightRing.lineWidth = max(1.0, 1.45 * scale * lineWidthScale)
    rightRing.stroke()

    let bridge = NSBezierPath()
    bridge.move(to: leftCenter)
    bridge.line(to: rightCenter)
    bridge.lineWidth = max(0.9, 1.2 * scale * lineWidthScale)
    bridge.lineCapStyle = .round
    bridge.stroke()

    let dotRadius = 1.85 * scale
    let centerDot = NSBezierPath(ovalIn: NSRect(
        x: cx - dotRadius,
        y: cy - dotRadius,
        width: dotRadius * 2,
        height: dotRadius * 2
    ))
    fillDot.setFill()
    centerDot.fill()
}

private func makeMenuBarIcon(state: ConnectionState) -> NSImage {
    let width: CGFloat = 24
    let height: CGFloat = 18
    let img = NSImage(size: NSSize(width: width, height: height))
    img.lockFocus()

    let markRect = NSRect(x: 0, y: 0, width: 18, height: 18)
    let black = NSColor.black
    drawTwinRingMark(in: markRect, stroke: black, fillDot: black, lineWidthScale: 1.45)

    // Tiny monochrome status dot in bottom-right corner
    let dotSize: CGFloat = 4.2
    let dotRect = NSRect(x: width - dotSize - 0.8, y: 2.2, width: dotSize, height: dotSize)
    let dotPath = NSBezierPath(ovalIn: dotRect)

    switch state {
    case .connected:
        black.setFill()
        dotPath.fill()
    case .waking:
        black.withAlphaComponent(0.45).setFill()
        dotPath.fill()
    case .warning, .offline, .missingBinary:
        dotPath.lineWidth = 1.15
        black.setStroke()
        dotPath.stroke()
    }

    img.unlockFocus()
    img.isTemplate = true
    return img
}

// MARK: - Native Monochrome Status / Loading View

private final class TwinRingView: NSView {
    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        drawTwinRingMark(in: bounds.insetBy(dx: 2, dy: 2), stroke: AnticoConfig.inkColor, fillDot: AnticoConfig.inkColor)
    }
}

private final class AnticoStateOverlayView: NSView {
    private let markView = TwinRingView()
    private let titleLabel = NSTextField(labelWithString: "Waking up antico…")
    private let subtitleLabel = NSTextField(labelWithString: "Starting your private desk view.")
    private let spinner = NSProgressIndicator()
    private let actionButton = NSButton(title: "Retry", target: nil, action: nil)
    private var onAction: (() -> Void)?

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        wantsLayer = true
        layer?.backgroundColor = AnticoConfig.bgColor.cgColor

        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .centerX
        stack.spacing = 12
        stack.translatesAutoresizingMaskIntoConstraints = false

        markView.translatesAutoresizingMaskIntoConstraints = false
        markView.widthAnchor.constraint(equalToConstant: 44).isActive = true
        markView.heightAnchor.constraint(equalToConstant: 44).isActive = true

        titleLabel.font = NSFont.systemFont(ofSize: 15, weight: .semibold)
        titleLabel.textColor = AnticoConfig.inkColor
        titleLabel.alignment = .center

        subtitleLabel.font = NSFont.systemFont(ofSize: 12, weight: .regular)
        subtitleLabel.textColor = AnticoConfig.mutedColor
        subtitleLabel.alignment = .center
        subtitleLabel.maximumNumberOfLines = 4
        subtitleLabel.lineBreakMode = .byWordWrapping
        subtitleLabel.preferredMaxLayoutWidth = 280

        spinner.style = .spinning
        spinner.controlSize = .small
        spinner.appearance = NSAppearance(named: .darkAqua)
        spinner.startAnimation(nil)

        actionButton.bezelStyle = .rounded
        actionButton.appearance = NSAppearance(named: .darkAqua)
        actionButton.target = self
        actionButton.action = #selector(didTapAction)
        actionButton.isHidden = true

        stack.addArrangedSubview(markView)
        stack.addArrangedSubview(titleLabel)
        stack.addArrangedSubview(subtitleLabel)
        stack.addArrangedSubview(spinner)
        stack.addArrangedSubview(actionButton)

        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.centerXAnchor.constraint(equalTo: centerXAnchor),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: leadingAnchor, constant: 28),
            stack.trailingAnchor.constraint(lessThanOrEqualTo: trailingAnchor, constant: -28),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) not supported")
    }

    func showWaking(_ subtitle: String = "Starting your private desk view.") {
        titleLabel.stringValue = "Waking up antico…"
        subtitleLabel.stringValue = subtitle
        spinner.isHidden = false
        spinner.startAnimation(nil)
        actionButton.isHidden = true
        onAction = nil
        isHidden = false
    }

    func showError(title: String, subtitle: String, buttonTitle: String = "Retry", action: @escaping () -> Void) {
        titleLabel.stringValue = title
        subtitleLabel.stringValue = subtitle
        spinner.stopAnimation(nil)
        spinner.isHidden = true
        actionButton.title = buttonTitle
        onAction = action
        actionButton.isHidden = false
        isHidden = false
    }

    @objc private func didTapAction() {
        onAction?()
    }
}

// MARK: - Reusable Dark Zero-Flash WebView Controller

private final class AnticoWebViewController: NSViewController, WKNavigationDelegate, WKUIDelegate, WKScriptMessageHandler {
    private let initialURL: URL
    private let isPopover: Bool
    private weak var appController: AppDelegate?
    private(set) var webView: WKWebView!
    private let overlayView = AnticoStateOverlayView()
    private var hasLoadedOnce = false

    init(url: URL, isPopover: Bool, appController: AppDelegate) {
        self.initialURL = url
        self.isPopover = isPopover
        self.appController = appController
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) not supported")
    }

    override func loadView() {
        let size = isPopover ? AnticoConfig.popoverSize : AnticoConfig.hubWindowSize
        let container = NSView(frame: NSRect(origin: .zero, size: size))
        container.appearance = NSAppearance(named: .darkAqua)
        container.wantsLayer = true
        container.layer?.backgroundColor = AnticoConfig.bgColor.cgColor

        let config = WKWebViewConfiguration()
        config.websiteDataStore = .default()
        config.preferences.setValue(true, forKey: "developerExtrasEnabled")
        let ucc = WKUserContentController()
        ucc.add(self, name: "antico")
        config.userContentController = ucc

        let wv = WKWebView(frame: container.bounds, configuration: config)
        wv.autoresizingMask = [.width, .height]
        wv.navigationDelegate = self
        wv.uiDelegate = self
        wv.appearance = NSAppearance(named: .darkAqua)
        wv.setValue(false, forKey: "drawsBackground")
        if #available(macOS 12.0, *) {
            wv.underPageBackgroundColor = AnticoConfig.bgColor
        }
        wv.wantsLayer = true
        wv.layer?.backgroundColor = AnticoConfig.bgColor.cgColor
        wv.isHidden = true
        self.webView = wv

        overlayView.frame = container.bounds
        overlayView.autoresizingMask = [.width, .height]

        container.addSubview(wv)
        container.addSubview(overlayView)
        self.view = container
    }

    func showWaking(_ subtitle: String = "Starting your private desk view.") {
        overlayView.showWaking(subtitle)
        if !hasLoadedOnce {
            webView.isHidden = true
        }
    }

    func showError(title: String, subtitle: String, buttonTitle: String = "Retry", action: @escaping () -> Void) {
        overlayView.showError(title: title, subtitle: subtitle, buttonTitle: buttonTitle, action: action)
        if !hasLoadedOnce {
            webView.isHidden = true
        }
    }

    func loadHubIfNeeded(forceReload: Bool = false) {
        guard let webView = webView else { return }
        if !hasLoadedOnce || forceReload {
            let req = URLRequest(url: initialURL, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 8)
            webView.load(req)
        } else {
            overlayView.isHidden = true
            webView.isHidden = false
        }
    }

    func reloadHub() {
        guard hasLoadedOnce else {
            loadHubIfNeeded(forceReload: true)
            return
        }
        webView.reload()
    }

    // MARK: WKNavigationDelegate

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        hasLoadedOnce = true
        webView.isHidden = false
        overlayView.isHidden = true
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        if (error as NSError).code == NSURLErrorCancelled { return }
        appController?.handleWebViewLoadFailure(in: self)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        if (error as NSError).code == NSURLErrorCancelled { return }
        appController?.handleWebViewLoadFailure(in: self)
    }

    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationAction: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        guard let url = navigationAction.request.url else {
            decisionHandler(.allow)
            return
        }

        if url.scheme?.lowercased() == "antico" {
            appController?.handleCustomURL(url)
            decisionHandler(.cancel)
            return
        }

        if url.absoluteString == "about:blank" {
            decisionHandler(.allow)
            return
        }

        if AnticoConfig.isLoopbackHubURL(url) {
            if isPopover && navigationAction.navigationType == .linkActivated {
                let query = url.query ?? ""
                if !query.contains("mode=popover") {
                    appController?.openFullHubWindow(url: url)
                    decisionHandler(.cancel)
                    return
                }
            }
            decisionHandler(.allow)
            return
        }

        if url.scheme?.lowercased() == "http" || url.scheme?.lowercased() == "https" {
            NSWorkspace.shared.open(url)
        }
        decisionHandler(.cancel)
    }

    // MARK: WKUIDelegate

    func webView(
        _ webView: WKWebView,
        createWebViewWith configuration: WKWebViewConfiguration,
        for navigationAction: WKNavigationAction,
        windowFeatures: WKWindowFeatures
    ) -> WKWebView? {
        if let url = navigationAction.request.url {
            if url.scheme?.lowercased() == "antico" {
                appController?.handleCustomURL(url)
            } else if AnticoConfig.isLoopbackHubURL(url) {
                if url.path.hasSuffix("/screen") {
                    NSWorkspace.shared.open(url)
                } else {
                    appController?.openFullHubWindow(url: url)
                }
            } else if url.scheme?.lowercased() == "http" || url.scheme?.lowercased() == "https" {
                NSWorkspace.shared.open(url)
            }
        } else {
            appController?.openFullHubWindow()
        }
        return nil
    }

    // MARK: WKScriptMessageHandler

    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        let action: String?
        if let str = message.body as? String {
            action = str
        } else if let dict = message.body as? [String: Any], let str = dict["action"] as? String {
            action = str
        } else {
            action = nil
        }

        guard let act = action?.lowercased() else { return }
        switch act {
        case "repair", "fix":
            appController?.runRepair()
        case "openhub", "hub", "expand", "open":
            appController?.openFullHubWindow()
        case "openemployee", "employee":
            appController?.openEmployeeApp()
        case "closepopover", "close":
            appController?.closePopover()
        case "quit":
            NSApp.terminate(nil)
        default:
            break
        }
    }
}

// MARK: - Carbon Global Hotkey Handler

private func carbonHotKeyCallback(
    _ nextHandler: EventHandlerCallRef?,
    _ event: EventRef?,
    _ userData: UnsafeMutableRawPointer?
) -> OSStatus {
    guard let userData = userData else { return OSStatus(eventNotHandledErr) }
    let delegate = Unmanaged<AppDelegate>.fromOpaque(userData).takeUnretainedValue()
    DispatchQueue.main.async {
        delegate.togglePopover(nil)
    }
    return noErr
}

// MARK: - AppDelegate

final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate, UNUserNotificationCenterDelegate {
    private var statusItem: NSStatusItem!
    private var popover: NSPopover!
    private var popoverVC: AnticoWebViewController!
    private var hubWindow: NSWindow?
    private var hubVC: AnticoWebViewController?

    private var connectionState: ConnectionState = .waking
    private var healthTimer: Timer?
    private var wakingTimer: Timer?
    private var wakingAttempts = 0
    private var isStartingHub = false
    private var isRepairing = false
    private var spawnedHubProcess: Process?

    private var hotKeyRef: EventHotKeyRef?
    private var eventHandlerRef: EventHandlerRef?
    private let urlSession: URLSession = {
        let cfg = URLSessionConfiguration.ephemeral
        cfg.timeoutIntervalForRequest = 2.0
        cfg.timeoutIntervalForResource = 2.5
        return URLSession(configuration: cfg)
    }()

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.appearance = NSAppearance(named: .darkAqua)
        NSApp.setActivationPolicy(.accessory)
        setupMainMenu()
        setupNotifications()
        setupStatusItem()
        setupPopover()
        registerGlobalHotKey()
        startHealthMonitor()
        ensureHubReadyAndLoad()
    }

    func applicationWillTerminate(_ notification: Notification) {
        healthTimer?.invalidate()
        wakingTimer?.invalidate()
        if let hk = hotKeyRef {
            UnregisterEventHotKey(hk)
            hotKeyRef = nil
        }
        if let eh = eventHandlerRef {
            RemoveEventHandler(eh)
            eventHandlerRef = nil
        }
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        for url in urls {
            handleCustomURL(url)
        }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag {
            openFullHubWindow()
        }
        return true
    }

    // MARK: Main Menu (enables ⌘C / ⌘V / ⌘A inside WKWebView inputs)

    private func setupMainMenu() {
        let mainMenu = NSMenu()

        let appMenuItem = NSMenuItem()
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Open Antico", action: #selector(openHubFromMenu(_:)), keyEquivalent: "o")
        appMenu.addItem(withTitle: "Fix & reconnect", action: #selector(repairFromMenu(_:)), keyEquivalent: "r")
        appMenu.addItem(NSMenuItem.separator())
        appMenu.addItem(withTitle: "Quit Antico", action: #selector(quitApp(_:)), keyEquivalent: "q")
        appMenuItem.submenu = appMenu
        mainMenu.addItem(appMenuItem)

        let editMenuItem = NSMenuItem()
        let editMenu = NSMenu(title: "Edit")
        editMenu.addItem(withTitle: "Undo", action: Selector(("undo:")), keyEquivalent: "z")
        editMenu.addItem(withTitle: "Redo", action: Selector(("redo:")), keyEquivalent: "Z")
        editMenu.addItem(NSMenuItem.separator())
        editMenu.addItem(withTitle: "Cut", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        editMenu.addItem(withTitle: "Copy", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        editMenu.addItem(withTitle: "Paste", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        editMenu.addItem(withTitle: "Select All", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        editMenuItem.submenu = editMenu
        mainMenu.addItem(editMenuItem)

        NSApp.mainMenu = mainMenu
    }

    // MARK: Notifications

    private func setupNotifications() {
        guard Bundle.main.bundleIdentifier != nil else { return }
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        center.requestAuthorization(options: [.alert, .sound]) { _, _ in }
    }

    private func sendNotification(title: String, body: String) {
        guard Bundle.main.bundleIdentifier != nil else { return }
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        let request = UNNotificationRequest(
            identifier: "com.antico.hub.\(UUID().uuidString)",
            content: content,
            trigger: nil
        )
        UNUserNotificationCenter.current().add(request, withCompletionHandler: nil)
    }

    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification,
        withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
        completionHandler([.banner, .sound])
    }

    // MARK: Status Item & Menu

    private func setupStatusItem() {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        guard let button = statusItem.button else { return }
        button.image = makeMenuBarIcon(state: .waking)
        button.imagePosition = .imageOnly
        button.toolTip = "Antico (⌃⌥A)"
        button.target = self
        button.action = #selector(statusItemClicked(_:))
        button.sendAction(on: [.leftMouseUp, .rightMouseUp])
    }

    private func updateConnectionState(_ next: ConnectionState) {
        guard connectionState != next else { return }
        connectionState = next
        DispatchQueue.main.async {
            self.statusItem.button?.image = makeMenuBarIcon(state: next)
            switch next {
            case .connected:
                self.statusItem.button?.toolTip = "Antico — connected (⌃⌥A)"
            case .waking:
                self.statusItem.button?.toolTip = "Antico — waking up… (⌃⌥A)"
            case .warning:
                self.statusItem.button?.toolTip = "Antico — needs attention (⌃⌥A)"
            case .missingBinary:
                self.statusItem.button?.toolTip = "Antico — not installed (⌃⌥A)"
            case .offline:
                self.statusItem.button?.toolTip = "Antico — offline (⌃⌥A)"
            }
        }
    }

    private func buildContextMenu() -> NSMenu {
        let menu = NSMenu()

        let headerTitle: String
        switch connectionState {
        case .connected: headerTitle = "● Connected"
        case .waking: headerTitle = "◐ Waking up…"
        case .warning: headerTitle = "○ Needs attention"
        case .missingBinary: headerTitle = "○ Not installed"
        case .offline: headerTitle = "○ Offline"
        }
        let statusLine = NSMenuItem(title: headerTitle, action: nil, keyEquivalent: "")
        statusLine.isEnabled = false
        menu.addItem(statusLine)
        menu.addItem(NSMenuItem.separator())

        let popItem = NSMenuItem(title: "Toggle quick view (⌃⌥A)", action: #selector(togglePopover(_:)), keyEquivalent: "")
        popItem.target = self
        menu.addItem(popItem)

        let fullItem = NSMenuItem(title: "Open Hub", action: #selector(openHubFromMenu(_:)), keyEquivalent: "o")
        fullItem.target = self
        menu.addItem(fullItem)

        menu.addItem(NSMenuItem.separator())

        let repairTitle = isRepairing ? "Fixing & reconnecting…" : "Fix & reconnect"
        let repairItem = NSMenuItem(title: repairTitle, action: #selector(repairFromMenu(_:)), keyEquivalent: "r")
        repairItem.target = self
        repairItem.isEnabled = !isRepairing
        menu.addItem(repairItem)

        if FileManager.default.isExecutableFile(atPath: AnticoConfig.employeeAppBinary) {
            let empItem = NSMenuItem(title: "Open employee status", action: #selector(openEmployeeFromMenu(_:)), keyEquivalent: "")
            empItem.target = self
            menu.addItem(empItem)
        }

        menu.addItem(NSMenuItem.separator())

        let quitItem = NSMenuItem(title: "Quit Antico", action: #selector(quitApp(_:)), keyEquivalent: "q")
        quitItem.target = self
        menu.addItem(quitItem)

        return menu
    }

    @objc private func statusItemClicked(_ sender: NSStatusBarButton) {
        let event = NSApp.currentEvent
        if event?.type == .rightMouseUp || (event?.modifierFlags.contains(.control) ?? false) {
            popover.performClose(nil)
            let menu = buildContextMenu()
            statusItem.menu = menu
            statusItem.button?.performClick(nil)
            statusItem.menu = nil
            return
        }
        togglePopover(sender)
    }

    // MARK: Popover

    private func setupPopover() {
        popoverVC = AnticoWebViewController(url: AnticoConfig.popoverURL, isPopover: true, appController: self)
        popover = NSPopover()
        popover.contentSize = AnticoConfig.popoverSize
        popover.behavior = .transient
        popover.animates = true
        popover.appearance = NSAppearance(named: .darkAqua)
        popover.contentViewController = popoverVC
    }

    @objc func togglePopover(_ sender: Any?) {
        guard let button = statusItem.button else { return }
        if popover.isShown {
            popover.performClose(sender)
        } else {
            NSApp.activate(ignoringOtherApps: true)
            popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
            ensureHubReadyAndLoad()
        }
    }

    func closePopover() {
        popover.performClose(nil)
    }

    // MARK: Full Hub Window

    @objc private func openHubFromMenu(_ sender: Any?) {
        openFullHubWindow()
    }

    func openFullHubWindow(url: URL? = nil) {
        closePopover()
        NSApp.setActivationPolicy(.regular)

        if let existing = hubWindow {
            existing.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            if let target = url, AnticoConfig.isLoopbackHubURL(target) {
                hubVC?.webView.load(URLRequest(url: target))
            } else {
                ensureHubReadyAndLoad()
            }
            return
        }

        let targetURL = (url != nil && AnticoConfig.isLoopbackHubURL(url)) ? url! : AnticoConfig.hubBaseURL
        let vc = AnticoWebViewController(url: targetURL, isPopover: false, appController: self)
        self.hubVC = vc

        let win = NSWindow(
            contentRect: NSRect(origin: .zero, size: AnticoConfig.hubWindowSize),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        win.title = "Antico"
        win.titleVisibility = .hidden
        win.appearance = NSAppearance(named: .darkAqua)
        win.titlebarAppearsTransparent = true
        win.backgroundColor = AnticoConfig.bgColor
        win.minSize = AnticoConfig.hubMinSize
        win.isReleasedWhenClosed = false
        win.delegate = self
        win.contentViewController = vc
        win.center()
        win.makeKeyAndOrderFront(nil)
        self.hubWindow = win

        NSApp.activate(ignoringOtherApps: true)
        ensureHubReadyAndLoad()
    }

    func windowWillClose(_ notification: Notification) {
        if (notification.object as? NSWindow) === hubWindow {
            hubWindow = nil
            hubVC = nil
            NSApp.setActivationPolicy(.accessory)
        }
    }

    // MARK: Global Hotkey (⌃⌥A)

    private func registerGlobalHotKey() {
        var eventType = EventTypeSpec(
            eventClass: OSType(kEventClassKeyboard),
            eventKind: UInt32(kEventHotKeyPressed)
        )
        let selfPtr = Unmanaged.passUnretained(self).toOpaque()
        let installStatus = InstallEventHandler(
            GetApplicationEventTarget(),
            carbonHotKeyCallback,
            1,
            &eventType,
            selfPtr,
            &eventHandlerRef
        )
        guard installStatus == noErr else { return }

        // Signature 'ANTC'
        let signature: OSType = 0x414E5443
        let hotKeyID = EventHotKeyID(signature: signature, id: 1)
        let modifiers = UInt32(controlKey | optionKey)
        let status = RegisterEventHotKey(
            UInt32(kVK_ANSI_A),
            modifiers,
            hotKeyID,
            GetApplicationEventTarget(),
            0,
            &hotKeyRef
        )
        if status != noErr {
            hotKeyRef = nil
        }
    }

    // MARK: URL Scheme Handling

    func handleCustomURL(_ url: URL) {
        guard url.scheme?.lowercased() == "antico" else { return }
        let host = (url.host ?? "").lowercased()
        let path = url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/")).lowercased()
        let cmd = host.isEmpty ? path : host

        switch cmd {
        case "repair", "fix":
            runRepair()
        case "hub", "open":
            openFullHubWindow()
        case "popover":
            if !popover.isShown {
                togglePopover(nil)
            }
        case "employee":
            openEmployeeApp()
        default:
            openFullHubWindow()
        }
    }

    // MARK: Health Monitoring & Auto-Spawn

    private func startHealthMonitor() {
        healthTimer?.invalidate()
        healthTimer = Timer.scheduledTimer(withTimeInterval: 8.0, repeats: true) { [weak self] _ in
            self?.checkHealth { alive in
                guard let self = self else { return }
                if alive {
                    self.updateConnectionState(.connected)
                } else if !FileManager.default.isExecutableFile(atPath: AnticoConfig.anticoBinary) {
                    self.updateConnectionState(.missingBinary)
                } else if !self.isStartingHub {
                    self.updateConnectionState(.offline)
                }
            }
        }
    }

    private func checkHealth(completion: @escaping (Bool) -> Void) {
        var req = URLRequest(url: AnticoConfig.healthURL, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 2.0)
        req.httpMethod = "GET"
        urlSession.dataTask(with: req) { _, response, error in
            let ok = (error == nil) && ((response as? HTTPURLResponse)?.statusCode == 200)
            DispatchQueue.main.async {
                completion(ok)
            }
        }.resume()
    }

    private func setOverlayWaking(_ subtitle: String = "Starting your private desk view.") {
        popoverVC.showWaking(subtitle)
        hubVC?.showWaking(subtitle)
    }

    private func setOverlayError(title: String, subtitle: String, buttonTitle: String = "Retry", action: @escaping () -> Void) {
        popoverVC.showError(title: title, subtitle: subtitle, buttonTitle: buttonTitle, action: action)
        hubVC?.showError(title: title, subtitle: subtitle, buttonTitle: buttonTitle, action: action)
    }

    private func ensureHubReadyAndLoad() {
        checkHealth { [weak self] alive in
            guard let self = self else { return }
            if alive {
                self.wakingTimer?.invalidate()
                self.isStartingHub = false
                self.updateConnectionState(.connected)
                self.popoverVC.loadHubIfNeeded()
                self.hubVC?.loadHubIfNeeded()
                return
            }

            guard FileManager.default.isExecutableFile(atPath: AnticoConfig.anticoBinary) else {
                self.updateConnectionState(.missingBinary)
                self.setOverlayError(
                    title: "Antico isn't installed yet",
                    subtitle: "Couldn't find ~/.local/bin/antico on this Mac. Run the installer, then hit Retry.",
                    buttonTitle: "Retry"
                ) { [weak self] in
                    self?.ensureHubReadyAndLoad()
                }
                return
            }

            self.updateConnectionState(.waking)
            self.setOverlayWaking("Waking up antico…")
            self.spawnHubIfNeeded()
            self.pollUntilHubReady()
        }
    }

    private func spawnHubIfNeeded() {
        if let proc = spawnedHubProcess, proc.isRunning {
            return
        }
        guard !isStartingHub else { return }
        isStartingHub = true

        let bin = AnticoConfig.anticoBinary
        let logDir = AnticoConfig.logDir
        try? FileManager.default.createDirectory(atPath: logDir, withIntermediateDirectories: true)

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: bin)
            proc.arguments = ["hub", "--bind", AnticoConfig.hubHost, "--port", "\(AnticoConfig.hubPort)"]

            let outPath = "\(logDir)/hub.out.log"
            let errPath = "\(logDir)/hub.err.log"
            if !FileManager.default.fileExists(atPath: outPath) {
                FileManager.default.createFile(atPath: outPath, contents: nil)
            }
            if !FileManager.default.fileExists(atPath: errPath) {
                FileManager.default.createFile(atPath: errPath, contents: nil)
            }

            let outHandle = FileHandle(forWritingAtPath: outPath)
            outHandle?.seekToEndOfFile()
            let errHandle = FileHandle(forWritingAtPath: errPath)
            errHandle?.seekToEndOfFile()

            proc.standardOutput = outHandle ?? FileHandle.nullDevice
            proc.standardError = errHandle ?? FileHandle.nullDevice
            proc.standardInput = FileHandle.nullDevice

            do {
                try proc.run()
                DispatchQueue.main.async {
                    self?.spawnedHubProcess = proc
                }
            } catch {
                DispatchQueue.main.async {
                    self?.isStartingHub = false
                    self?.updateConnectionState(.warning)
                    self?.setOverlayError(
                        title: "Couldn't wake up antico",
                        subtitle: error.localizedDescription,
                        buttonTitle: "Fix & reconnect"
                    ) { [weak self] in
                        self?.runRepair()
                    }
                }
            }
        }
    }

    private func pollUntilHubReady() {
        wakingTimer?.invalidate()
        wakingAttempts = 0

        wakingTimer = Timer.scheduledTimer(withTimeInterval: 0.45, repeats: true) { [weak self] timer in
            guard let self = self else {
                timer.invalidate()
                return
            }
            self.wakingAttempts += 1
            self.checkHealth { [weak self] alive in
                guard let self = self else { return }
                if alive {
                    timer.invalidate()
                    self.isStartingHub = false
                    self.updateConnectionState(.connected)
                    self.popoverVC.loadHubIfNeeded(forceReload: true)
                    self.hubVC?.loadHubIfNeeded(forceReload: true)
                } else if self.wakingAttempts >= 34 {
                    timer.invalidate()
                    self.isStartingHub = false
                    self.updateConnectionState(.warning)
                    self.setOverlayError(
                        title: "Still couldn't connect",
                        subtitle: "Check ~/.antico/logs/hub.err.log or try Fix & reconnect.",
                        buttonTitle: "Fix & reconnect"
                    ) { [weak self] in
                        self?.runRepair()
                    }
                }
            }
        }
    }

    fileprivate func handleWebViewLoadFailure(in vc: AnticoWebViewController) {
        if !FileManager.default.isExecutableFile(atPath: AnticoConfig.anticoBinary) {
            updateConnectionState(.missingBinary)
            vc.showError(
                title: "Antico isn't installed yet",
                subtitle: "Couldn't find ~/.local/bin/antico on this Mac.",
                buttonTitle: "Retry"
            ) { [weak self] in
                self?.ensureHubReadyAndLoad()
            }
            return
        }
        updateConnectionState(.waking)
        ensureHubReadyAndLoad()
    }

    // MARK: Fix & Reconnect

    @objc private func repairFromMenu(_ sender: Any?) {
        runRepair()
    }

    func runRepair() {
        guard !isRepairing else { return }

        guard FileManager.default.isExecutableFile(atPath: AnticoConfig.anticoBinary) else {
            updateConnectionState(.missingBinary)
            sendNotification(title: "Antico", body: "Couldn't find ~/.local/bin/antico on this Mac.")
            return
        }

        isRepairing = true
        updateConnectionState(.waking)

        let bin = AnticoConfig.anticoBinary
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: bin)
            proc.arguments = ["repair", "--json"]
            let outPipe = Pipe()
            let errPipe = Pipe()
            proc.standardOutput = outPipe
            proc.standardError = errPipe
            proc.standardInput = FileHandle.nullDevice

            var ok = false
            var message = "Hit a snag trying to reconnect."

            do {
                try proc.run()
                proc.waitUntilExit()
                let outData = outPipe.fileHandleForReading.readDataToEndOfFile()
                let errData = errPipe.fileHandleForReading.readDataToEndOfFile()

                if let json = try? JSONSerialization.jsonObject(with: outData) as? [String: Any] {
                    ok = (json["ok"] as? Bool) ?? (proc.terminationStatus == 0)
                    if ok {
                        message = "Yo, all back online"
                    } else if let summary = json["summary"] as? String, !summary.isEmpty {
                        message = summary
                    } else {
                        message = "Couldn't finish reconnecting."
                    }
                } else if proc.terminationStatus == 0 {
                    ok = true
                    message = "Yo, all back online"
                } else {
                    let errStr = String(data: errData, encoding: .utf8)?
                        .trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                    if !errStr.isEmpty {
                        message = String(errStr.prefix(140))
                    }
                }
            } catch {
                message = "Couldn't run repair: \(error.localizedDescription)"
            }

            DispatchQueue.main.async {
                guard let self = self else { return }
                self.isRepairing = false
                self.sendNotification(title: "Antico", body: message)
                if ok {
                    self.updateConnectionState(.connected)
                    self.popoverVC.reloadHub()
                    self.hubVC?.reloadHub()
                    self.ensureHubReadyAndLoad()
                } else {
                    self.updateConnectionState(.warning)
                }
            }
        }
    }

    // MARK: Employee App & Quit

    @objc private func openEmployeeFromMenu(_ sender: Any?) {
        openEmployeeApp()
    }

    func openEmployeeApp() {
        let bin = AnticoConfig.employeeAppBinary
        guard FileManager.default.isExecutableFile(atPath: bin) else {
            sendNotification(title: "Antico", body: "Employee status app isn't installed yet.")
            return
        }
        DispatchQueue.global(qos: .userInitiated).async {
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: bin)
            proc.standardOutput = FileHandle.nullDevice
            proc.standardError = FileHandle.nullDevice
            proc.standardInput = FileHandle.nullDevice
            try? proc.run()
        }
    }

    @objc private func quitApp(_ sender: Any?) {
        NSApp.terminate(nil)
    }
}

// MARK: - Entry Point

@main
enum AnticoMain {
    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.run()
    }
}
