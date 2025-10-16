(function() {
    var containerId = "unity-container-{unique_id}";
    var canvasId = "unity-canvas-{unique_id}";
    var loadingBarId = "unity-loading-bar-{unique_id}";
    var progressBarFullId = "unity-progress-bar-full-{unique_id}";
    var warningBannerId = "unity-warning-{unique_id}";
    
    var container = document.querySelector("#" + containerId);
    var canvas = document.querySelector("#" + canvasId);
    var loadingBar = document.querySelector("#" + loadingBarId);
    var progressBarFull = document.querySelector("#" + progressBarFullId);
    var warningBanner = document.querySelector("#" + warningBannerId);

    function unityShowBanner(msg, type) {
        function updateBannerVisibility() {
            warningBanner.style.display = warningBanner.children.length ? 'block' : 'none';
        }
        var div = document.createElement('div');
        div.innerHTML = msg;
        warningBanner.appendChild(div);
        if (type == 'error') div.style = 'background: red; padding: 10px;';
        else {
            if (type == 'warning') div.style = 'background: yellow; padding: 10px;';
            setTimeout(function() {
                warningBanner.removeChild(div);
                updateBannerVisibility();
            }, 5000);
        }
        updateBannerVisibility();
    }

    var buildUrl = "{webgl_path}";
    var loaderUrl = buildUrl + "/Build/Package.loader.js";
    var config = {
        arguments: [],
        dataUrl: buildUrl + "/Build/Package.data.unityweb",
        frameworkUrl: buildUrl + "/Build/Package.framework.js.unityweb",
        codeUrl: buildUrl + "/Build/Package.wasm.unityweb",
        streamingAssetsUrl: buildUrl + "/StreamingAssets",
        companyName: "DefaultCompany",
        productName: "DigitalHuman",
        productVersion: "0.1.0",
        showBanner: unityShowBanner,
    };

    loadingBar.style.display = "block";

    var script = document.createElement("script");
    script.src = loaderUrl;
    script.onload = () => {
        if (typeof createUnityInstance !== 'undefined') {
            createUnityInstance(canvas, config, (progress) => {
                progressBarFull.style.width = 100 * progress + "%";
            }).then((unityInstance) => {
                loadingBar.style.display = "none";
                console.log("数字人模型加载完成");
            }).catch((message) => {
                console.error("数字人模型加载失败:", message);
                loadingBar.innerHTML = '<div style="color: #ff6b6b;">数字人模型加载失败</div>';
            });
        } else {
            console.error("Unity WebGL加载器未找到");
            loadingBar.innerHTML = '<div style="color: #ff6b6b;">Unity WebGL加载器未找到</div>';
        }
    };
    script.onerror = () => {
        console.error("无法加载Unity WebGL加载器");
        loadingBar.innerHTML = '<div style="color: #ff6b6b;">无法加载Unity WebGL加载器</div>';
    };
    document.body.appendChild(script);
})();
