-- ~/.config/jadm/plugins/debrid/alldebrid.lua
-- AllDebrid resolver (API v4). Set the ALLDEBRID_API_KEY environment variable,
-- or fill in your AllDebrid API key below. The key is sent only in the
-- Authorization header and is never printed.
local API_KEY = "YOUR_ALLDEBRID_API_KEY_HERE"

-- Hoster domains whose links AllDebrid should unlock, e.g. { "1fichier.com", "rapidgator.net" }.
-- Empty by default, so this plugin only takes magnet links and leaves other
-- http downloads alone.
local HOSTS = {}

local API = "https://api.alldebrid.com"
local POLL_ATTEMPTS = 10
local POLL_DELAY_MS = 2000

local function api_key()
    local env = os.getenv("ALLDEBRID_API_KEY")
    if env and env ~= "" then
        return env
    end
    if API_KEY ~= "YOUR_ALLDEBRID_API_KEY_HERE" and API_KEY ~= "" then
        return API_KEY
    end
    return nil
end

local function urlencode(s)
    return (tostring(s):gsub("[^%w%-%._~]", function(c)
        return string.format("%%%02X", string.byte(c))
    end))
end

local function unescape(s)
    return (s:gsub("\\/", "/"))
end

-- POST a form to the API. Returns the response text when AllDebrid answered
-- {"status":"success"}, or nil after printing the error code (never the key).
local function call(path, form, key)
    local headers = {
        ["Authorization"] = "Bearer " .. key,
        ["Content-Type"] = "application/x-www-form-urlencoded",
    }
    local status, text = jadm.http.post(API .. path, form, headers)
    text = text or ""
    if status == 200 and text:match('"status"%s*:%s*"success"') then
        return text
    end
    local code = text:match('"code"%s*:%s*"([%w_]+)"') or ("HTTP " .. tostring(status))
    if code:match("^AUTH_") then
        print("[AllDebrid] Error: the API key was rejected (" .. code .. "). Check ALLDEBRID_API_KEY or alldebrid.lua")
    else
        print("[AllDebrid] Error on " .. path .. ": " .. code)
    end
    return nil
end

local function host_listed(url)
    local host = url:match("^https?://([^/:?#]+)")
    if not host then
        return false
    end
    host = host:lower()
    for _, h in ipairs(HOSTS) do
        h = h:lower()
        if host == h or host:sub(-(#h + 1)) == "." .. h then
            return true
        end
    end
    return false
end

local function unlock(link, key)
    local text = call("/v4/link/unlock", "link=" .. urlencode(link), key)
    if not text then
        return nil
    end
    local direct = text:match('"link"%s*:%s*"([^"]+)"')
    if not direct or direct == "" then
        print("[AllDebrid] Error: no direct link in the unlock answer (the host may need a delayed link)")
        return nil
    end
    return unescape(direct)
end

local function resolve_magnet(magnet, key)
    local text = call("/v4/magnet/upload", "magnets[]=" .. urlencode(magnet), key)
    if not text then
        return nil
    end
    local id = text:match('"id"%s*:%s*(%d+)')
    if not id then
        local code = text:match('"code"%s*:%s*"([%w_]+)"')
        print("[AllDebrid] Error: the magnet was not accepted" .. (code and (" (" .. code .. ")") or ""))
        return nil
    end

    local ready = text:match('"ready"%s*:%s*true') ~= nil
    for attempt = 1, POLL_ATTEMPTS do
        if ready then
            break
        end
        jadm.sleep(POLL_DELAY_MS)
        local st = call("/v4.1/magnet/status", "id=" .. id, key)
        if not st then
            return nil
        end
        local code = tonumber(st:match('"statusCode"%s*:%s*(%d+)'))
        if code == 4 then
            ready = true
        elseif code and code > 4 then
            print("[AllDebrid] Error: the magnet failed on AllDebrid (statusCode " .. code .. ")")
            return nil
        end
    end
    if not ready then
        print("[AllDebrid] Error: the magnet is not ready yet; try again later")
        return nil
    end

    local files = call("/v4/magnet/files", "id[]=" .. id, key)
    if not files then
        return nil
    end
    -- Files are {"n": name, "s": size, "l": link}; take the first link.
    local link = files:match('"l"%s*:%s*"([^"]+)"')
    if not link then
        print("[AllDebrid] Error: no file links in the magnet")
        return nil
    end
    return unlock(unescape(link), key)
end

jadm.register_debrid({
    name = "AllDebrid",
    can_handle = function(url)
        return url:match("^magnet:") ~= nil or host_listed(url)
    end,
    resolve = function(url)
        local key = api_key()
        if not key then
            print("[AllDebrid] Error: API key is not configured (set ALLDEBRID_API_KEY or edit alldebrid.lua)")
            return nil
        end
        if url:match("^magnet:") then
            return resolve_magnet(url, key)
        end
        return unlock(url, key)
    end,
})
