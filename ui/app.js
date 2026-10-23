// UI Controller for Windows Android F-Droid Launcher

const MOCK_APPS = [
    {
        package_name: "org.fdroid.fdroid",
        name: "F-Droid Marketplace",
        summary: "Free and Open Source Android app repository client",
        version_name: "1.18.0",
        version_code: 1018000,
        category: "tools",
        download_url: "https://f-droid.org/repo/org.fdroid.fdroid_1018000.apk",
        installed: false
    },
    {
        package_name: "org.mozilla.fennec_fdroid",
        name: "Fennec F-Droid",
        summary: "Privacy-focused web browser based on Firefox",
        version_name: "122.0.0",
        version_code: 122000,
        category: "internet",
        download_url: "https://f-droid.org/repo/fennec.apk",
        installed: false
    },
    {
        package_name: "org.videolan.vlc",
        name: "VLC Media Player",
        summary: "Open-source multimedia player for video and audio",
        version_name: "3.5.4",
        version_code: 3050400,
        category: "media",
        download_url: "https://f-droid.org/repo/vlc.apk",
        installed: false
    },
    {
        package_name: "com.termux",
        name: "Termux Terminal",
        summary: "Terminal emulator and Linux environment app",
        version_name: "0.118.0",
        version_code: 118,
        category: "tools",
        download_url: "https://f-droid.org/repo/termux.apk",
        installed: false
    },
    {
        package_name: "org.osmand.plus",
        name: "OsmAnd Maps",
        summary: "Offline maps and navigation based on OpenStreetMap",
        version_name: "4.6.8",
        version_code: 468,
        category: "tools",
        download_url: "https://f-droid.org/repo/osmand.apk",
        installed: false
    },
    {
        package_name: "com.beemdevelopment.aether",
        name: "SuperTuxKart",
        summary: "3D open-source arcade kart racing game",
        version_name: "1.4.0",
        version_code: 140,
        category: "games",
        download_url: "https://f-droid.org/repo/supertuxkart.apk",
        installed: false
    }
];

class LauncherUI {
    constructor() {
        this.apps = [...MOCK_APPS];
        this.installedApps = [];
        this.downloadQueue = [];
        this.selectedApp = null;
        this.currentCategory = "all";
        this.searchQuery = "";

        this.initElements();
        this.bindEvents();
        this.checkFirstRun();
        this.renderCatalog();
        this.updateRuntimeStatus("online", "Connected (127.0.0.1:58526)");
    }

    initElements() {
        this.navItems = document.querySelectorAll(".nav-item");
        this.tabViews = document.querySelectorAll(".tab-view");
        this.searchInput = document.getElementById("search-input");
        this.appGrid = document.getElementById("app-grid");
        this.installedGrid = document.getElementById("installed-app-grid");
        this.queueList = document.getElementById("queue-list");
        this.categoryPills = document.querySelectorAll(".pill");
        this.appCountText = document.getElementById("app-count-text");
        this.statusDot = document.getElementById("status-dot");
        this.statusText = document.getElementById("status-text");
        this.downloadBadge = document.getElementById("download-badge");

        // Modal elements
        this.appModal = document.getElementById("app-modal");
        this.modalTitle = document.getElementById("modal-app-title");
        this.modalPackage = document.getElementById("modal-app-package");
        this.modalSummary = document.getElementById("modal-app-summary");
        this.modalVersion = document.getElementById("modal-app-version");
        this.modalIcon = document.getElementById("modal-app-icon");
        this.modalInstallBtn = document.getElementById("modal-install-btn");
        this.modalLaunchBtn = document.getElementById("modal-launch-btn");
        this.modalCloseBtn = document.getElementById("modal-close-btn");

        // First Run Modal
        this.firstRunModal = document.getElementById("first-run-modal");
        this.startSetupBtn = document.getElementById("start-setup-btn");
        this.firstRunProgressBox = document.getElementById("first-run-progress-box");
        this.firstRunStatusText = document.getElementById("first-run-status-text");
        this.firstRunPercentText = document.getElementById("first-run-percent-text");
        this.firstRunProgressFill = document.getElementById("first-run-progress-fill");
    }

    bindEvents() {
        // Tab switching
        this.navItems.forEach(btn => {
            btn.addEventListener("click", () => {
                const tab = btn.getAttribute("data-tab");
                this.switchTab(tab, btn);
            });
        });

        // Search filtering
        this.searchInput.addEventListener("input", (e) => {
            this.searchQuery = e.target.value.toLowerCase();
            this.renderCatalog();
        });

        // Category pills
        this.categoryPills.forEach(pill => {
            pill.addEventListener("click", () => {
                this.categoryPills.forEach(p => p.classList.remove("active"));
                pill.classList.add("active");
                this.currentCategory = pill.getAttribute("data-category");
                this.renderCatalog();
            });
        });

        // Modal close
        this.modalCloseBtn.addEventListener("click", () => this.closeModal());
        this.appModal.addEventListener("click", (e) => {
            if (e.target === this.appModal) this.closeModal();
        });

        // Modal Action
        this.modalInstallBtn.addEventListener("click", () => {
            if (this.selectedApp) {
                this.startDownloadAndInstall(this.selectedApp);
                this.closeModal();
            }
        });

        this.modalLaunchBtn.addEventListener("click", () => {
            if (this.selectedApp) {
                this.launchApp(this.selectedApp);
                this.closeModal();
            }
        });

        // First Run Action
        if (this.startSetupBtn) {
            this.startSetupBtn.addEventListener("click", () => this.executeFirstRunSetup());
        }
    }

    checkFirstRun() {
        const completed = localStorage.getItem("win_android_first_run_completed");
        if (completed === "true") {
            this.firstRunModal.classList.remove("active");
        } else {
            this.firstRunModal.classList.add("active");
        }
    }

    executeFirstRunSetup() {
        this.startSetupBtn.style.display = "none";
        this.firstRunProgressBox.style.display = "flex";

        const steps = [
            { text: "Downloading Android Platform Tools (ADB)...", percent: 25 },
            { text: "Extracting ADB binaries to %LOCALAPPDATA%\\WinAndroidFDroid\\runtime\\...", percent: 50 },
            { text: "Downloading Scrcpy Display Streamer...", percent: 75 },
            { text: "Parsing & caching F-Droid Index v2...", percent: 95 },
            { text: "First-Run Setup Completed!", percent: 100 }
        ];

        let index = 0;
        const interval = setInterval(() => {
            if (index >= steps.length) {
                clearInterval(interval);
                localStorage.setItem("win_android_first_run_completed", "true");
                setTimeout(() => {
                    this.firstRunModal.classList.remove("active");
                }, 600);
                return;
            }

            const step = steps[index];
            this.firstRunStatusText.textContent = step.text;
            this.firstRunPercentText.textContent = `${step.percent}%`;
            this.firstRunProgressFill.style.width = `${step.percent}%`;
            index++;
        }, 800);
    }

    switchTab(tabId, navBtn) {
        this.navItems.forEach(btn => btn.classList.remove("active"));
        this.tabViews.forEach(view => view.classList.remove("active"));

        navBtn.classList.add("active");
        document.getElementById(`tab-${tabId}`).classList.add("active");

        if (tabId === "installed") {
            this.renderInstalled();
        } else if (tabId === "downloads") {
            this.renderQueue();
        }
    }

    updateRuntimeStatus(state, message) {
        this.statusDot.className = `status-indicator ${state}`;
        this.statusText.textContent = message;
    }

    renderCatalog() {
        let filtered = this.apps.filter(app => {
            const matchesCategory = this.currentCategory === "all" || app.category === this.currentCategory;
            const matchesSearch = !this.searchQuery ||
                app.name.toLowerCase().includes(this.searchQuery) ||
                app.package_name.toLowerCase().includes(this.searchQuery) ||
                app.summary.toLowerCase().includes(this.searchQuery);

            return matchesCategory && matchesSearch;
        });

        this.appCountText.textContent = `${filtered.length} apps available`;

        if (filtered.length === 0) {
            this.appGrid.innerHTML = `
                <div class="empty-state">
                    <p>No F-Droid applications found matching "${this.searchQuery}".</p>
                </div>
            `;
            return;
        }

        this.appGrid.innerHTML = filtered.map(app => this.createAppCard(app)).join("");

        document.querySelectorAll(".app-card").forEach(card => {
            card.addEventListener("click", () => {
                const pkg = card.getAttribute("data-package");
                const app = this.apps.find(a => a.package_name === pkg);
                if (app) this.openModal(app);
            });
        });
    }

    createAppCard(app) {
        const isInstalled = app.installed;
        const initial = app.name.charAt(0);

        return `
            <div class="app-card" data-package="${app.package_name}">
                <div class="app-card-header">
                    <div class="app-icon">${initial}</div>
                    <div class="app-meta">
                        <span class="app-title">${app.name}</span>
                        <span class="app-pkg">${app.package_name}</span>
                    </div>
                </div>
                <p class="app-summary">${app.summary}</p>
                <div class="app-card-footer">
                    <span class="version-tag">v${app.version_name}</span>
                    <button class="btn ${isInstalled ? 'btn-secondary' : 'btn-primary'}">
                        ${isInstalled ? 'Launch' : 'Install'}
                    </button>
                </div>
            </div>
        `;
    }

    renderInstalled() {
        const installed = this.apps.filter(a => a.installed);
        document.getElementById("installed-count-text").textContent = `${installed.length} apps installed`;

        if (installed.length === 0) {
            this.installedGrid.innerHTML = `
                <div class="empty-state">
                    <p>No Android applications installed yet.</p>
                </div>
            `;
            return;
        }

        this.installedGrid.innerHTML = installed.map(app => this.createAppCard(app)).join("");
    }

    renderQueue() {
        if (this.downloadQueue.length === 0) {
            this.queueList.innerHTML = `
                <div class="empty-state">
                    <p>No active or pending downloads in queue.</p>
                </div>
            `;
            return;
        }

        this.queueList.innerHTML = this.downloadQueue.map(item => `
            <div class="settings-card" style="margin-bottom: 0.85rem;">
                <div class="setting-row">
                    <div>
                        <span class="setting-title">${item.app.name}</span>
                        <span class="setting-desc">${item.status} (${item.progress}%)</span>
                    </div>
                    <span class="version-tag">${item.app.version_name}</span>
                </div>
            </div>
        `).join("");
    }

    openModal(app) {
        this.selectedApp = app;
        this.modalTitle.textContent = app.name;
        this.modalPackage.textContent = app.package_name;
        this.modalSummary.textContent = app.summary;
        this.modalVersion.textContent = `v${app.version_name} (${app.version_code})`;
        this.modalIcon.textContent = app.name.charAt(0);

        if (app.installed) {
            this.modalInstallBtn.style.display = "none";
            this.modalLaunchBtn.style.display = "inline-flex";
        } else {
            this.modalInstallBtn.style.display = "inline-flex";
            this.modalLaunchBtn.style.display = "none";
        }

        this.appModal.classList.add("active");
    }

    closeModal() {
        this.appModal.classList.remove("active");
        this.selectedApp = null;
    }

    startDownloadAndInstall(app) {
        const queueItem = { app, status: "Downloading APK...", progress: 25 };
        this.downloadQueue.push(queueItem);
        this.downloadBadge.textContent = this.downloadQueue.length;

        setTimeout(() => {
            queueItem.status = "Verifying SHA-256 Checksum...";
            queueItem.progress = 60;
            this.renderQueue();
        }, 1000);

        setTimeout(() => {
            queueItem.status = "Executing silent ADB Install...";
            queueItem.progress = 85;
            this.renderQueue();
        }, 2000);

        setTimeout(() => {
            app.installed = true;
            queueItem.status = "Installation Complete!";
            queueItem.progress = 100;
            this.renderCatalog();
            this.renderQueue();
        }, 3200);
    }

    launchApp(app) {
        alert(`Launching ${app.name} (${app.package_name}) via Scrcpy display window!`);
    }
}

document.addEventListener("DOMContentLoaded", () => {
    window.launcherUI = new LauncherUI();
});
